use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{error::Error, fs, path::Path};
use url::{Host, Url};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub browser: Browser,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<RuleSettings>,
}

#[derive(Clone, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Browser {
    pub bundle_id: String,
    pub default_profile_directory: String,
}

#[derive(Clone, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSettings {
    pub profile_directory: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exact_hosts: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub host_patterns: Vec<String>,
}

struct Rule {
    profile_directory: String,
    domains: Vec<String>,
    exact_hosts: Vec<String>,
    host_patterns: Vec<Regex>,
}

pub struct Config {
    browser: Browser,
    rules: Vec<Rule>,
}

pub struct Route<'a> {
    pub bundle_id: &'a str,
    pub profile_directory: &'a str,
    pub rule_number: Option<usize>,
    pub url: Url,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        fs::read_to_string(path)
            .map_err(Into::into)
            .and_then(|contents| Self::parse(&contents))
            .map_err(|error| format!("{}: {error}", path.display()).into())
    }

    fn parse(contents: &str) -> Result<Self> {
        Self::from_settings(toml::from_str(contents)?)
    }

    pub fn from_settings(settings: Settings) -> Result<Self> {
        let Settings { browser, rules } = settings;
        validate_profile(&browser.default_profile_directory)
            .map_err(|error| format!("default profile: {error}"))?;
        if !browser.bundle_id.contains('.')
            || !browser.bundle_id.split('.').all(|part| {
                !part.is_empty() && part.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
            })
        {
            return Err("invalid browser.bundle_id".into());
        }

        let rules = rules
            .into_iter()
            .enumerate()
            .map(|(index, settings)| {
                Rule::compile(settings)
                    .map_err(|error| format!("rule {}: {error}", index + 1).into())
            })
            .collect::<Result<_>>()?;

        Ok(Self { browser, rules })
    }

    pub fn route(&self, input: &str) -> Result<Route<'_>> {
        let url = Url::parse(input)?;
        if !matches!(url.scheme(), "https" | "http") {
            return Err("expected an HTTP or HTTPS URL".into());
        }

        let matched_rule = match url.host() {
            Some(Host::Domain(host)) => {
                let host = host.strip_suffix('.').unwrap_or(host);
                self.rules
                    .iter()
                    .enumerate()
                    .find(|(_, rule)| rule.matches(host))
            }
            _ => None,
        };

        Ok(Route {
            bundle_id: &self.browser.bundle_id,
            profile_directory: matched_rule
                .map_or(&self.browser.default_profile_directory, |(_, rule)| {
                    &rule.profile_directory
                }),
            rule_number: matched_rule.map(|(index, _)| index + 1),
            url,
        })
    }
}

impl Rule {
    fn compile(settings: RuleSettings) -> Result<Self> {
        validate_profile(&settings.profile_directory)?;
        if settings.domains.is_empty()
            && settings.exact_hosts.is_empty()
            && settings.host_patterns.is_empty()
        {
            return Err("expected at least one domain, host, or pattern".into());
        }
        Ok(Self {
            profile_directory: settings.profile_directory,
            domains: settings
                .domains
                .into_iter()
                .map(normalize_host)
                .collect::<Result<_>>()
                .map_err(|error| format!("domains: {error}"))?,
            exact_hosts: settings
                .exact_hosts
                .into_iter()
                .map(normalize_host)
                .collect::<Result<_>>()
                .map_err(|error| format!("exact hosts: {error}"))?,
            host_patterns: settings
                .host_patterns
                .iter()
                .map(|pattern| compile_pattern(pattern))
                .collect::<Result<_>>()?,
        })
    }

    fn matches(&self, host: &str) -> bool {
        self.exact_hosts.iter().any(|exact| host == exact)
            || self.domains.iter().any(|domain| {
                host == domain
                    || host
                        .strip_suffix(domain)
                        .is_some_and(|prefix| prefix.ends_with('.'))
            })
            || self
                .host_patterns
                .iter()
                .any(|pattern| pattern.is_match(host))
    }
}

fn validate_profile(profile: &str) -> Result<()> {
    if profile.trim().is_empty()
        || matches!(profile, "." | "..")
        || profile.contains(['/', '\\'])
        || profile.chars().any(char::is_control)
    {
        return Err(
            "expected a Chrome profile directory name, such as Default or Profile 2".into(),
        );
    }
    Ok(())
}

fn normalize_host(host: String) -> Result<String> {
    let host = host.strip_suffix('.').unwrap_or(&host);
    if !host.split('.').all(|label| valid_label(label, false)) {
        return Err(format!("invalid hostname {host:?}").into());
    }
    Ok(host.to_ascii_lowercase())
}

fn valid_label(label: &str, wildcard: bool) -> bool {
    !label.is_empty()
        && label.len() <= 63
        && label
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || (wildcard && byte == b'*'))
}

fn compile_pattern(pattern: &str) -> Result<Regex> {
    let pattern = pattern.to_ascii_lowercase();
    let pattern = pattern.strip_suffix('.').unwrap_or(&pattern);
    let (prefix, labels) = pattern
        .strip_prefix("**.")
        .map_or(("", pattern), |suffix| (r"(?:[a-z0-9-]+\.)*", suffix));
    if labels.contains("**") || !labels.split('.').all(|label| valid_label(label, true)) {
        return Err(format!("invalid host pattern {pattern:?}").into());
    }

    let expression = labels
        .split('.')
        // Wildcards consume at least one character within each label.
        .map(|label| label.replace('*', "[a-z0-9-]+"))
        .collect::<Vec<_>>()
        .join(r"\.");
    Ok(Regex::new(&format!(r"\A{prefix}{expression}\z"))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_hostname_boundaries() {
        let config = Config::parse(include_str!("../config.example.toml")).unwrap();
        for (url, profile) in [
            ("https://work.example", "Profile 2"),
            ("http://sub.COMPANY.EXAMPLE.:8080/path", "Profile 2"),
            ("https://ca.test-work.example.net", "Profile 2"),
            ("https://test-work.example.net", "Profile 2"),
            ("https://git.example.net", "Profile 2"),
            ("https://sub.git.example.net", "Default"),
            ("https://-work.example.net", "Default"),
            ("https://evil-work.example", "Default"),
            ("https://work.example.example.org", "Default"),
            ("https://work.example@example.org", "Default"),
            ("https://127.0.0.1/?site=work.example", "Default"),
        ] {
            assert_eq!(
                config.route(url).unwrap().profile_directory,
                profile,
                "{url}"
            );
        }
        assert!(config.route("file:///work.example").is_err());
        assert!(config.route("work.example").is_err());
    }

    #[test]
    fn checks_rule_order_and_single_label_wildcards() {
        let config = Config::parse(
            r#"
[browser]
bundle_id = "com.google.Chrome"
default_profile_directory = "Default"

[[rules]]
profile_directory = "First"
host_patterns = ["*.example.com"]

[[rules]]
profile_directory = "Second"
domains = ["example.com"]
"#,
        )
        .unwrap();
        assert_eq!(
            config.route("https://a.example.com").unwrap().rule_number,
            Some(1)
        );
        assert_eq!(
            config.route("https://a.b.example.com").unwrap().rule_number,
            Some(2)
        );
        assert_eq!(
            config.route("https://example.com").unwrap().rule_number,
            Some(2)
        );
        assert_eq!(
            config.route("https://example.org").unwrap().rule_number,
            None
        );
    }

    #[test]
    fn rejects_invalid_configuration() {
        let config = include_str!("../config.example.toml");
        assert!(Config::parse(&config.replace("**.*-work", "*.**-work")).is_err());
        assert!(Config::parse(&config.replace("Profile 2", "../Profile 2")).is_err());
        assert!(Config::parse(&config.replace("exact_hosts", "unknown")).is_err());
    }
}
