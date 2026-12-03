use super::Delegate;
use crate::{
    config::{Config, Result, RuleSettings},
    config_editor::Editor,
    config_path, user_config_path,
};
use objc2::{MainThreadOnly, rc::Retained, runtime::Sel, sel};
use objc2_app_kit::{
    NSAccessibility, NSBackingStoreType, NSBezelStyle, NSBorderType, NSBox, NSBoxType, NSButton,
    NSColor, NSEventModifierFlags, NSFont, NSScrollView, NSTableColumn, NSTableView, NSTextField,
    NSTextView, NSView, NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{NSIndexSet, NSPoint, NSRect, NSSize, NSString};
use std::cell::{Cell, RefCell};

const WIDTH: f64 = 700.0;
const HEIGHT: f64 = 620.0;

pub(super) struct SettingsWindow {
    pub window: Retained<NSWindow>,
    pub table: Retained<NSTableView>,
    pub browser_status: Retained<NSTextField>,
    pub make_default: Retained<NSButton>,
    editor: RefCell<Option<Editor>>,
    selected: Cell<Option<usize>>,
    refreshing: Cell<bool>,
    default_profile: Retained<NSTextField>,
    rule_profile: Retained<NSTextField>,
    domains: Retained<NSTextField>,
    hosts: Retained<NSTextView>,
    patterns: Retained<NSTextField>,
    example_url: Retained<NSTextField>,
    preview: Retained<NSTextField>,
    feedback: Retained<NSTextField>,
    rule_error: Retained<NSTextField>,
    add: Retained<NSButton>,
    remove: Retained<NSButton>,
    up: Retained<NSButton>,
    down: Retained<NSButton>,
    save: Retained<NSButton>,
    check: Retained<NSButton>,
}

impl SettingsWindow {
    pub fn new(owner: &Delegate) -> Self {
        let mtm = owner.mtm();
        // The window lives on the AppKit main thread and the delegate retains it.
        let window = unsafe {
            let window = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                frame(0.0, 0.0, WIDTH, HEIGHT),
                NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Closable
                    | NSWindowStyleMask::Miniaturizable,
                NSBackingStoreType::Buffered,
                false,
            );
            window.setReleasedWhenClosed(false);
            window
        };
        window.setTitle(&ns("Link Router Settings"));
        window.center();
        let view = NSView::initWithFrame(NSView::alloc(mtm), frame(0.0, 0.0, WIDTH, HEIGHT));
        window.setContentView(Some(&view));

        heading(&view, "Link Router", frame(24.0, 559.0, 410.0, 34.0), 26.0);
        let browser_status = label(&view, "", frame(24.0, 532.0, 410.0, 22.0));
        let make_default = button(
            &view,
            owner,
            "Make Default Browser",
            sel!(setLinkRouterAsDefaultFromSettings:),
            frame(450.0, 546.0, 226.0, 32.0),
        );
        separator(&view, 514.0);

        heading(
            &view,
            "Default Chrome profile",
            frame(24.0, 480.0, 265.0, 24.0),
            15.0,
        );
        let default_profile = field(
            &view,
            "Default Chrome profile",
            "Default",
            frame(24.0, 448.0, 208.0, 26.0),
        );
        let hint = label(
            &view,
            "Profile directory, as shown in chrome://version",
            frame(250.0, 449.0, 422.0, 22.0),
        );
        secondary(&hint);

        heading(
            &view,
            "Routing rules",
            frame(24.0, 407.0, 232.0, 24.0),
            15.0,
        );
        let order = label(
            &view,
            "First matching rule wins.",
            frame(24.0, 386.0, 232.0, 18.0),
        );
        secondary(&order);
        let scroll =
            NSScrollView::initWithFrame(NSScrollView::alloc(mtm), frame(24.0, 217.0, 220.0, 162.0));
        scroll.setBorderType(NSBorderType::BezelBorder);
        scroll.setHasVerticalScroller(true);
        let table =
            NSTableView::initWithFrame(NSTableView::alloc(mtm), frame(0.0, 0.0, 216.0, 162.0));
        let column = NSTableColumn::initWithIdentifier(NSTableColumn::alloc(mtm), &ns("rules"));
        column.setWidth(216.0);
        column.setEditable(false);
        table.addTableColumn(&column);
        table.setHeaderView(None);
        table.setUsesAlternatingRowBackgroundColors(true);
        table.setRowHeight(26.0);
        table.setAccessibilityLabel(Some(&ns("Routing rules")));
        scroll.setDocumentView(Some(&table));
        view.addSubview(&scroll);

        let add = button(
            &view,
            owner,
            "Add Rule",
            sel!(addRule:),
            frame(24.0, 179.0, 103.0, 31.0),
        );
        let remove = button(
            &view,
            owner,
            "Remove",
            sel!(removeRule:),
            frame(134.0, 179.0, 110.0, 31.0),
        );
        let up = button(
            &view,
            owner,
            "Move Up",
            sel!(moveUp:),
            frame(24.0, 144.0, 103.0, 31.0),
        );
        let down = button(
            &view,
            owner,
            "Move Down",
            sel!(moveDown:),
            frame(134.0, 144.0, 110.0, 31.0),
        );

        let rule_profile = rule_field(&view, "Chrome profile for this rule", "Profile 2", 382.0);
        let domains = rule_field(
            &view,
            "Domains and subdomains",
            "example.org, another.example",
            323.0,
        );
        let hosts = host_list(&view);
        let patterns = rule_field(
            &view,
            "Host patterns",
            "*.example.org, **.*-test.example.org",
            184.0,
        );
        let pattern_hint = label(
            &view,
            "Use commas or line breaks. * matches within one label.",
            frame(272.0, 162.0, 404.0, 18.0),
        );
        secondary(&pattern_hint);
        let rule_error = wrapping_label(&view, frame(272.0, 120.0, 404.0, 36.0));

        separator(&view, 116.0);
        heading(&view, "Check a URL", frame(24.0, 89.0, 220.0, 21.0), 14.0);
        let example_url = field(
            &view,
            "URL to check",
            "https://example.org/",
            frame(24.0, 58.0, 518.0, 27.0),
        );
        let check = button(
            &view,
            owner,
            "Check URL",
            sel!(checkURL:),
            frame(553.0, 54.0, 123.0, 34.0),
        );
        let preview = label(&view, "", frame(24.0, 37.0, 652.0, 19.0));
        let feedback = label(&view, "", frame(24.0, 9.0, 410.0, 22.0));
        let reload = button(
            &view,
            owner,
            "Reload",
            sel!(reloadConfig:),
            frame(456.0, 5.0, 100.0, 30.0),
        );
        reload.setToolTip(Some(&ns("Read config.toml again")));
        let save = button(
            &view,
            owner,
            "Save Rules",
            sel!(saveRules:),
            frame(558.0, 5.0, 118.0, 30.0),
        );
        save.setKeyEquivalent(&ns("s"));
        save.setKeyEquivalentModifierMask(NSEventModifierFlags::Command);

        // Returning from the URL field previews the draft without saving it.
        unsafe {
            example_url.setTarget(Some(owner));
            example_url.setAction(Some(sel!(checkURL:)));
        }
        window.recalculateKeyViewLoop();
        window.setInitialFirstResponder(Some(&default_profile));

        Self {
            window,
            table,
            browser_status,
            make_default,
            default_profile,
            rule_profile,
            domains,
            hosts,
            patterns,
            example_url,
            preview,
            feedback,
            rule_error,
            add,
            remove,
            up,
            down,
            save,
            check,
            editor: RefCell::new(None),
            selected: Cell::new(None),
            refreshing: Cell::new(false),
        }
    }

    pub fn reload(&self, owner: &Delegate, confirm: bool) {
        self.capture();
        if confirm
            && self
                .editor
                .borrow()
                .as_ref()
                .is_some_and(Editor::has_changes)
            && !owner.confirm_reload()
        {
            return;
        }
        let result = (|| {
            let user_path = user_config_path().ok_or("Your home directory could not be found.")?;
            Editor::load(user_path, &config_path()?)
        })();
        match result {
            Ok(editor) => {
                self.default_profile
                    .setStringValue(&ns(&editor.settings.browser.default_profile_directory));
                *self.editor.borrow_mut() = Some(editor);
                self.refresh(Some(0));
                self.message("Settings loaded.", false);
            }
            Err(error) => {
                if self.editor.borrow().is_none() {
                    self.refresh(None);
                }
                self.message(&format!("Couldn’t load config.toml: {error}"), true);
            }
        }
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.capture();
        self.editor
            .borrow()
            .as_ref()
            .is_some_and(Editor::has_changes)
    }

    fn capture(&self) {
        self.window.makeFirstResponder(None);
        let mut editor = self.editor.borrow_mut();
        let Some(editor) = editor.as_mut() else {
            return;
        };
        let value = self.default_profile.stringValue().to_string();
        editor.settings.browser.default_profile_directory = value.trim().to_owned();

        if let Some(index) = self.selected.get()
            && let Some(rule) = editor.settings.rules.get_mut(index)
        {
            let value = self.rule_profile.stringValue().to_string();
            rule.profile_directory = value.trim().to_owned();
            rule.domains = entries(&self.domains.stringValue().to_string());
            rule.exact_hosts = entries(&self.hosts.string().to_string());
            rule.host_patterns = entries(&self.patterns.stringValue().to_string());
        }
    }

    pub fn select(&self) {
        if self.refreshing.get() {
            return;
        }
        let selected = usize::try_from(self.table.selectedRow()).ok();
        if selected != self.selected.get() {
            self.capture();
            self.refresh(selected);
            self.window.makeFirstResponder(Some(&self.table));
        }
    }

    fn refresh(&self, selected: Option<usize>) {
        let editor = self.editor.borrow();
        let count = editor
            .as_ref()
            .map_or(0, |editor| editor.settings.rules.len());
        let selected = selected.filter(|&index| index < count);
        self.selected.set(selected);
        let rule = selected.and_then(|index| editor.as_ref()?.settings.rules.get(index));
        self.rule_profile
            .setStringValue(&ns(rule.map_or("", |rule| &rule.profile_directory)));
        self.domains.setStringValue(&ns(
            &rule.map_or_else(String::new, |rule| rule.domains.join(", "))
        ));
        self.hosts.setString(&ns(
            &rule.map_or_else(String::new, |rule| rule.exact_hosts.join("\n"))
        ));
        self.patterns.setStringValue(&ns(
            &rule.map_or_else(String::new, |rule| rule.host_patterns.join(", "))
        ));
        let editing = editor.is_some();
        drop(editor);

        self.refreshing.set(true);
        self.table.reloadData();
        if let Some(index) = selected {
            self.table.selectRowIndexes_byExtendingSelection(
                &NSIndexSet::indexSetWithIndex(index),
                false,
            );
            self.table.scrollRowToVisible(index as isize);
        }
        self.refreshing.set(false);
        self.default_profile.setEnabled(editing);
        self.add.setEnabled(editing);
        self.check.setEnabled(editing);
        self.save.setEnabled(editing);
        self.remove.setEnabled(selected.is_some());
        self.up.setEnabled(selected.is_some_and(|index| index > 0));
        self.down
            .setEnabled(selected.is_some_and(|index| index + 1 < count));
        self.hosts.setEditable(selected.is_some());
        for field in [&self.rule_profile, &self.domains, &self.patterns] {
            field.setEnabled(selected.is_some());
        }
        self.rule_error.setStringValue(&ns(""));
        self.preview.setStringValue(&ns(""));
    }

    pub fn row_count(&self) -> isize {
        self.editor
            .borrow()
            .as_ref()
            .map_or(0, |editor| editor.settings.rules.len()) as isize
    }

    pub fn row_label(&self, index: usize) -> Option<String> {
        let editor = self.editor.borrow();
        let rule = editor.as_ref()?.settings.rules.get(index)?;
        let profile = if rule.profile_directory.is_empty() {
            "New rule"
        } else {
            &rule.profile_directory
        };
        let first = rule
            .domains
            .first()
            .or_else(|| rule.exact_hosts.first())
            .or_else(|| rule.host_patterns.first());
        Some(match first {
            Some(host) => format!("{}. {} · {}", index + 1, profile, host),
            None => format!("{}. {}", index + 1, profile),
        })
    }

    pub fn add(&self) {
        self.capture();
        let index = {
            let mut state = self.editor.borrow_mut();
            let Some(editor) = state.as_mut() else { return };
            editor.settings.rules.push(RuleSettings::default());
            editor.settings.rules.len() - 1
        };
        self.refresh(Some(index));
        self.window.makeFirstResponder(Some(&self.rule_profile));
        self.message("Rule added. Save to apply your changes.", false);
    }

    pub fn remove(&self) {
        self.capture();
        let Some(index) = self.selected.get() else {
            return;
        };
        let next = {
            let mut state = self.editor.borrow_mut();
            let Some(editor) = state.as_mut() else { return };
            editor.settings.rules.remove(index);
            editor
                .settings
                .rules
                .len()
                .checked_sub(1)
                .map(|last| index.min(last))
        };
        self.refresh(next);
        self.message("Rule removed. Save to apply your changes.", false);
    }

    pub fn move_rule(&self, delta: isize) {
        self.capture();
        let Some(index) = self.selected.get() else {
            return;
        };
        let Some(next) = index.checked_add_signed(delta) else {
            return;
        };
        {
            let mut state = self.editor.borrow_mut();
            let Some(editor) = state.as_mut() else { return };
            if next >= editor.settings.rules.len() {
                return;
            }
            editor.settings.rules.swap(index, next);
        }
        self.refresh(Some(next));
        self.message("Rule moved. Save to apply your changes.", false);
    }

    pub fn save(&self) {
        self.capture();
        let result = {
            let mut state = self.editor.borrow_mut();
            let Some(editor) = state.as_mut() else { return };
            editor.save()
        };
        match result {
            Ok(()) => {
                self.refresh(self.selected.get());
                self.message("Saved. Rules apply to the next link.", false);
            }
            Err(error) => self.report_error(&error.to_string()),
        }
    }

    pub fn check(&self) {
        self.capture();
        self.preview.setStringValue(&ns(""));
        let result = (|| -> Result<String> {
            let state = self.editor.borrow();
            let editor = state.as_ref().ok_or("Load config.toml first.")?;
            let config = Config::from_settings(editor.settings.clone())?;
            let url = self.example_url.stringValue().to_string();
            if url.trim().is_empty() {
                return Err("Enter an HTTP or HTTPS URL to check.".into());
            }
            let route = config
                .route(url.trim())
                .map_err(|error| format!("URL: {error}"))?;
            let basis = route.rule_number.map_or_else(
                || "default profile".into(),
                |number| format!("rule {number}"),
            );
            Ok(format!(
                "{} · {}{}",
                route.profile_directory,
                basis,
                if editor.has_changes() {
                    " · unsaved rules"
                } else {
                    ""
                }
            ))
        })();
        match result {
            Ok(result) => {
                self.rule_error.setStringValue(&ns(""));
                self.preview.setTextColor(Some(&NSColor::labelColor()));
                self.preview.setStringValue(&ns(&result));
            }
            Err(error) => {
                let text = error.to_string();
                if text.starts_with("rule ") || text.starts_with("default profile:") {
                    self.report_error(&text);
                } else {
                    self.preview.setTextColor(Some(&NSColor::systemRedColor()));
                    self.preview.setStringValue(&ns(&text));
                    self.window.makeFirstResponder(Some(&self.example_url));
                }
            }
        }
    }

    fn report_error(&self, error: &str) {
        if error.starts_with("default profile:") {
            self.message(error, true);
            self.window.makeFirstResponder(Some(&self.default_profile));
        } else if let Some((number, detail)) = error
            .strip_prefix("rule ")
            .and_then(|rest| rest.split_once(": "))
            && let Ok(number) = number.parse::<usize>()
        {
            self.refresh(number.checked_sub(1));
            self.rule_error
                .setTextColor(Some(&NSColor::systemRedColor()));
            self.rule_error
                .setStringValue(&ns(&format!("Rule {number}: {detail}")));
            let input: &objc2_app_kit::NSResponder = if detail.starts_with("domains:") {
                &self.domains
            } else if detail.starts_with("exact hosts:") {
                &self.hosts
            } else if detail.starts_with("invalid host pattern") {
                &self.patterns
            } else {
                &self.rule_profile
            };
            self.window.makeFirstResponder(Some(input));
        } else {
            self.message(error, true);
        }
    }

    fn message(&self, text: &str, error: bool) {
        let color = if error {
            NSColor::systemRedColor()
        } else {
            NSColor::labelColor()
        };
        self.feedback.setTextColor(Some(&color));
        self.feedback.setStringValue(&ns(text));
        self.feedback.setToolTip(Some(&ns(text)));
    }
}

fn entries(value: &str) -> Vec<String> {
    value
        .split([',', '\n'])
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_owned)
        .collect()
}

pub(super) fn ns(text: &str) -> Retained<NSString> {
    NSString::from_str(text)
}

fn frame(x: f64, y: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
}

fn label(view: &NSView, text: &str, rect: NSRect) -> Retained<NSTextField> {
    let field = NSTextField::labelWithString(&ns(text), view.mtm());
    field.setFrame(rect);
    view.addSubview(&field);
    field
}

fn heading(view: &NSView, text: &str, rect: NSRect, size: f64) {
    label(view, text, rect).setFont(Some(&NSFont::boldSystemFontOfSize(size)));
}

fn secondary(label: &NSTextField) {
    label.setTextColor(Some(&NSColor::secondaryLabelColor()));
}

fn wrapping_label(view: &NSView, rect: NSRect) -> Retained<NSTextField> {
    let label = NSTextField::wrappingLabelWithString(&ns(""), view.mtm());
    label.setFrame(rect);
    view.addSubview(&label);
    label
}

fn field(view: &NSView, title: &str, placeholder: &str, rect: NSRect) -> Retained<NSTextField> {
    let field = NSTextField::initWithFrame(NSTextField::alloc(view.mtm()), rect);
    field.setEditable(true);
    field.setBezeled(true);
    field.setPlaceholderString(Some(&ns(placeholder)));
    field.setAccessibilityLabel(Some(&ns(title)));
    view.addSubview(&field);
    field
}

fn rule_field(view: &NSView, title: &str, placeholder: &str, y: f64) -> Retained<NSTextField> {
    label(view, title, frame(272.0, y + 24.0, 404.0, 19.0));
    field(view, title, placeholder, frame(272.0, y, 404.0, 25.0))
}

fn host_list(view: &NSView) -> Retained<NSTextView> {
    label(view, "Exact hosts", frame(272.0, 301.0, 404.0, 19.0));
    let scroll = NSTextView::scrollableTextView(view.mtm());
    scroll.setFrame(frame(272.0, 228.0, 404.0, 71.0));
    scroll.setBorderType(NSBorderType::BezelBorder);
    scroll.setHasVerticalScroller(true);
    let text = scroll
        .documentView()
        .and_then(|view| view.downcast::<NSTextView>().ok())
        .expect("AppKit creates an NSTextView for scrollableTextView");
    text.setAccessibilityLabel(Some(&ns("Exact hosts")));
    text.setRichText(false);
    text.setAutomaticQuoteSubstitutionEnabled(false);
    text.setAutomaticDashSubstitutionEnabled(false);
    text.setAutomaticSpellingCorrectionEnabled(false);
    text.setTextContainerInset(NSSize::new(4.0, 3.0));
    text.setFont(Some(&NSFont::systemFontOfSize(13.0)));
    view.addSubview(&scroll);
    text
}

fn button(
    view: &NSView,
    owner: &Delegate,
    text: &str,
    action: Sel,
    rect: NSRect,
) -> Retained<NSButton> {
    // The retained application delegate implements each action with the sender argument.
    let button = unsafe {
        NSButton::buttonWithTitle_target_action(&ns(text), Some(owner), Some(action), view.mtm())
    };
    button.setBezelStyle(NSBezelStyle::Push);
    button.setFrame(rect);
    view.addSubview(&button);
    button
}

fn separator(view: &NSView, y: f64) {
    let line = NSBox::initWithFrame(NSBox::alloc(view.mtm()), frame(24.0, y, WIDTH - 48.0, 1.0));
    line.setBoxType(NSBoxType::Separator);
    view.addSubview(&line);
}
