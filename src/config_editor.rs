use crate::config::{Config, Result, Settings};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

pub struct Editor {
    pub settings: Settings,
    user_path: PathBuf,
    saved: Option<(PathBuf, String)>,
    original: Settings,
}

impl Editor {
    pub fn load(user_path: PathBuf, fallback: &Path) -> Result<Self> {
        let saved = snapshot(&user_path)?;
        let contents = match &saved {
            Some((_, contents)) => contents.clone(),
            None => fs::read_to_string(fallback)?,
        };
        let settings: Settings = toml::from_str(&contents)?;
        Ok(Self {
            original: settings.clone(),
            settings,
            user_path,
            saved,
        })
    }

    pub fn has_changes(&self) -> bool {
        self.settings != self.original
    }

    pub fn save(&mut self) -> Result<()> {
        Config::from_settings(self.settings.clone())?;
        if snapshot(&self.user_path)? != self.saved {
            return Err("config.toml changed on disk. Reload it before saving.".into());
        }
        if self.saved.is_some() && !self.has_changes() {
            return Ok(());
        }

        let target = self
            .saved
            .as_ref()
            .map_or(&self.user_path, |(path, _)| path)
            .clone();
        let parent = target
            .parent()
            .ok_or("config.toml needs a parent directory")?;
        fs::create_dir_all(parent)?;

        let contents = toml::to_string_pretty(&self.settings)?;
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        if self.saved.is_some() {
            file.as_file()
                .set_permissions(fs::metadata(&target)?.permissions())?;
        }
        file.write_all(contents.as_bytes())?;
        file.as_file().sync_all()?;

        if snapshot(&self.user_path)? != self.saved {
            return Err("config.toml changed on disk. Reload it before saving.".into());
        }
        if self.saved.is_some() {
            file.persist(&target)?;
        } else {
            file.persist_noclobber(&target)?;
        }
        let canonical = fs::canonicalize(&target)?;
        self.saved = Some((canonical, contents));
        self.original = self.settings.clone();
        Ok(())
    }
}

fn snapshot(path: &Path) -> Result<Option<(PathBuf, String)>> {
    match fs::symlink_metadata(path) {
        Ok(_) => {
            let target = fs::canonicalize(path)?;
            let contents = fs::read_to_string(&target)?;
            Ok(Some((target, contents)))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_only_valid_edits_and_protects_external_updates() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let bundled = temp.path().join("bundled.toml");
        let user = temp.path().join("app-data/config.toml");
        fs::write(&bundled, include_str!("../config.example.toml"))?;

        let mut editor = Editor::load(user.clone(), &bundled)?;
        editor.settings.browser.default_profile_directory = "../invalid".into();
        assert!(editor.save().is_err());
        assert!(!user.exists());

        editor.settings.browser.default_profile_directory = "Profile 5".into();
        editor.save()?;
        assert_eq!(
            Config::load(&user)?
                .route("https://example.org")?
                .profile_directory,
            "Profile 5"
        );
        assert_eq!(
            Config::load(&user)?
                .route("https://work.example")?
                .profile_directory,
            "Profile 2"
        );

        let external = include_str!("../config.example.toml");
        fs::write(&user, external)?;
        editor.settings.browser.default_profile_directory = "Profile 7".into();
        assert!(editor.save().is_err());
        assert_eq!(fs::read_to_string(&user)?, external);
        Ok(())
    }

    #[test]
    fn saves_a_symlinked_config_at_its_target() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let real = temp.path().join("dotfiles.toml");
        let user = temp.path().join("config.toml");
        fs::write(&real, include_str!("../config.example.toml"))?;
        std::os::unix::fs::symlink(&real, &user)?;

        let mut editor = Editor::load(user.clone(), &real)?;
        editor.settings.browser.default_profile_directory = "Profile 8".into();
        editor.save()?;
        assert!(fs::symlink_metadata(&user)?.file_type().is_symlink());
        assert_eq!(
            Config::load(&real)?
                .route("https://example.org")?
                .profile_directory,
            "Profile 8"
        );
        Ok(())
    }
}
