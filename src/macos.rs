mod settings;

use crate::{
    config::{Config, Result, Route},
    config_path,
};
use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSAccessibility, NSAlert, NSAlertFirstButtonReturn, NSAlertStyle, NSApplication,
    NSApplicationDelegate, NSControlTextEditingDelegate, NSImage, NSMenu, NSMenuItem,
    NSSquareStatusItemLength, NSStatusBar, NSStatusItem, NSTableColumn, NSTableView,
    NSTableViewDataSource, NSTableViewDelegate, NSTextField, NSView, NSWorkspace,
};
use objc2_foundation::{
    NSArray, NSBundle, NSError, NSNotification, NSObject, NSObjectProtocol, NSURL,
};
use settings::{SettingsWindow, ns};
use std::{
    cell::{Cell, OnceCell},
    process::Command,
};

#[derive(Default)]
struct AppState {
    window: OnceCell<SettingsWindow>,
    status_item: OnceCell<Retained<NSStatusItem>>,
    setting_default: Cell<bool>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = AppState]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        #[allow(non_snake_case)]
        fn applicationDidFinishLaunching(&self, _: &NSNotification) {
            self.ivars().status_item.get_or_init(|| self.create_status_item());
        }

        #[unsafe(method(application:openURLs:))]
        #[allow(non_snake_case)]
        fn application_openURLs(&self, _app: &NSApplication, urls: &NSArray<NSURL>) {
            if let Err(error) = open_urls(urls) {
                let alert = NSAlert::new(self.mtm());
                alert.setAlertStyle(NSAlertStyle::Warning);
                alert.setMessageText(&ns("Link Router couldn’t open a link"));
                alert.setInformativeText(&ns(&error.to_string()));
                alert.runModal();
            }
        }

        #[unsafe(method(applicationOpenUntitledFile:))]
        #[allow(non_snake_case)]
        fn applicationOpenUntitledFile(&self, app: &NSApplication) -> bool {
            self.show_settings(app);
            true
        }

        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        #[allow(non_snake_case)]
        fn applicationShouldHandleReopen_hasVisibleWindows(&self, app: &NSApplication, _visible: bool) -> bool {
            self.show_settings(app);
            false
        }

        #[unsafe(method(applicationShouldTerminate:))]
        #[allow(non_snake_case)]
        fn applicationShouldTerminate(&self, _: &NSApplication) -> objc2_app_kit::NSApplicationTerminateReply {
            if self.settings().is_some_and(SettingsWindow::has_unsaved_changes) && !self.confirm_quit() {
                objc2_app_kit::NSApplicationTerminateReply::TerminateCancel
            } else {
                objc2_app_kit::NSApplicationTerminateReply::TerminateNow
            }
        }

        #[unsafe(method(applicationDidBecomeActive:))]
        #[allow(non_snake_case)]
        fn applicationDidBecomeActive(&self, _notification: &NSNotification) {
            self.refresh_default_status(None);
        }
    }

    unsafe impl NSTableViewDataSource for Delegate {
        #[unsafe(method(numberOfRowsInTableView:))]
        #[allow(non_snake_case)]
        fn numberOfRowsInTableView(&self, _: &NSTableView) -> isize {
            self.settings().map_or(0, SettingsWindow::row_count)
        }
    }

    unsafe impl NSControlTextEditingDelegate for Delegate {}

    unsafe impl NSTableViewDelegate for Delegate {
        #[unsafe(method_id(tableView:viewForTableColumn:row:))]
        #[allow(non_snake_case)]
        fn tableView_viewForTableColumn_row(
            &self,
            _: &NSTableView,
            _: Option<&NSTableColumn>,
            row: isize,
        ) -> Option<Retained<NSView>> {
            usize::try_from(row).ok()
                .and_then(|row| self.settings()?.row_label(row))
                .map(|text| NSTextField::labelWithString(&ns(&text), self.mtm()).into_super().into_super())
        }

        #[unsafe(method(tableViewSelectionDidChange:))]
        #[allow(non_snake_case)]
        fn tableViewSelectionDidChange(&self, _: &NSNotification) {
            if let Some(ui) = self.settings() {
                ui.select();
            }
        }
    }

    impl Delegate {
        #[unsafe(method(openLinkRouterSettings:))]
        fn open_settings(&self, _: &AnyObject) {
            self.show_settings(&NSApplication::sharedApplication(self.mtm()));
        }

        #[unsafe(method(quitLinkRouter:))]
        fn quit(&self, sender: &AnyObject) {
            NSApplication::sharedApplication(self.mtm()).terminate(Some(sender));
        }

        #[unsafe(method(addRule:))]
        fn add_rule(&self, _: &AnyObject) {
            if let Some(ui) = self.settings() {
                ui.add();
            }
        }

        #[unsafe(method(removeRule:))]
        fn remove_rule(&self, _: &AnyObject) {
            if let Some(ui) = self.settings() {
                ui.remove();
            }
        }

        #[unsafe(method(moveUp:))]
        fn move_up(&self, _: &AnyObject) {
            if let Some(ui) = self.settings() {
                ui.move_rule(-1);
            }
        }

        #[unsafe(method(moveDown:))]
        fn move_down(&self, _: &AnyObject) {
            if let Some(ui) = self.settings() {
                ui.move_rule(1);
            }
        }

        #[unsafe(method(reloadConfig:))]
        fn reload_config(&self, _: &AnyObject) {
            if let Some(ui) = self.settings() {
                ui.reload(self, true);
            }
        }

        #[unsafe(method(saveRules:))]
        fn save_rules(&self, _: &AnyObject) {
            if let Some(ui) = self.settings() {
                ui.save();
            }
        }

        #[unsafe(method(checkURL:))]
        fn check_url(&self, _: &AnyObject) {
            if let Some(ui) = self.settings() {
                ui.check();
            }
        }

        #[unsafe(method(setLinkRouterAsDefaultFromSettings:))]
        fn make_default(&self, sender: &AnyObject) {
            let Some(ui) = self.settings() else { return };
            if self.ivars().setting_default.get()
                || !ui.window.isKeyWindow()
                || !ui.make_default.isEnabled()
                || !sender.downcast_ref::<objc2_app_kit::NSButton>()
                    .is_some_and(|button| std::ptr::eq(&*ui.make_default, button))
            {
                return;
            }
            self.ivars().setting_default.set(true);
            ui.make_default.setEnabled(false);
            ui.browser_status.setStringValue(&ns("Waiting for macOS…"));
            self.set_next_scheme();
        }
    }
);

impl Delegate {
    fn settings(&self) -> Option<&SettingsWindow> {
        self.ivars().window.get()
    }

    fn create_status_item(&self) -> Retained<NSStatusItem> {
        let mtm = self.mtm();
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength);
        if let Some(button) = item.button(mtm) {
            let name = ns("Link Router");
            button.setAccessibilityLabel(Some(&name));
            button.setToolTip(Some(&name));
            if let Some(icon) = NSImage::imageWithSystemSymbolName_accessibilityDescription(
                &ns("link"),
                Some(&name),
            ) {
                icon.setTemplate(true);
                button.setImage(Some(&icon));
            } else {
                button.setTitle(&ns("LR"));
            }
        }

        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns("Link Router"));
        for (title, action) in [
            ("Settings…", sel!(openLinkRouterSettings:)),
            ("Quit Link Router", sel!(quitLinkRouter:)),
        ] {
            // Each action is implemented by the application delegate, with one sender argument.
            let entry = unsafe {
                let entry = NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(mtm),
                    &ns(title),
                    Some(action),
                    &ns(""),
                );
                entry.setTarget(Some(self));
                entry
            };
            if menu.numberOfItems() > 0 {
                menu.addItem(&NSMenuItem::separatorItem(mtm));
            }
            menu.addItem(&entry);
        }
        item.setMenu(Some(&menu));
        item
    }

    fn show_settings(&self, app: &NSApplication) {
        if self.settings().is_none() {
            let ui = self
                .ivars()
                .window
                .get_or_init(|| SettingsWindow::new(self));
            // The application's retained delegate outlives the table.
            unsafe {
                ui.table.setDelegate(Some(ProtocolObject::from_ref(self)));
                ui.table.setDataSource(Some(ProtocolObject::from_ref(self)));
            }
            install_menu(app);
            ui.reload(self, false);
        }
        if let Some(ui) = self.settings() {
            self.refresh_default_status(None);
            #[allow(deprecated)]
            app.activateIgnoringOtherApps(true);
            ui.window.makeKeyAndOrderFront(None);
        }
    }

    fn confirm_reload(&self) -> bool {
        let alert = NSAlert::new(self.mtm());
        alert.setMessageText(&ns("Discard unsaved changes?"));
        alert.setInformativeText(&ns("Reload reads the latest config.toml from disk."));
        alert.addButtonWithTitle(&ns("Cancel"));
        alert.addButtonWithTitle(&ns("Discard and Reload"));
        alert.runModal() != NSAlertFirstButtonReturn
    }

    fn confirm_quit(&self) -> bool {
        let alert = NSAlert::new(self.mtm());
        alert.setMessageText(&ns("Quit without saving?"));
        alert.setInformativeText(&ns("Your rule changes are still in the settings window."));
        alert.addButtonWithTitle(&ns("Cancel"));
        alert.addButtonWithTitle(&ns("Discard and Quit"));
        alert.runModal() != NSAlertFirstButtonReturn
    }

    fn refresh_default_status(&self, error: Option<&str>) {
        let Some(ui) = self.settings() else { return };
        if self.ivars().setting_default.get() {
            return;
        }
        let [http, https] = default_schemes();
        let status = match (http, https) {
            (true, true) => "Default browser for HTTP and HTTPS",
            (true, false) => "Default for HTTP only",
            (false, true) => "Default for HTTPS only",
            (false, false) => "Not the default browser",
        };
        ui.browser_status.setStringValue(&ns(status));
        ui.browser_status.setToolTip(Some(&ns(status)));
        ui.make_default.setEnabled(!(http && https));
        if let Some(error) = error {
            let alert = NSAlert::new(self.mtm());
            alert.setMessageText(&ns("Couldn’t make Link Router the default browser"));
            alert.setInformativeText(&ns(&format!("{status}. {error}")));
            alert.runModal();
        }
    }

    fn set_next_scheme(&self) {
        let [has_http, has_https] = default_schemes();
        let scheme = match (has_http, has_https) {
            (false, _) => "http",
            (true, false) => "https",
            (true, true) => {
                self.ivars().setting_default.set(false);
                self.refresh_default_status(None);
                return;
            }
        };
        if !NSWorkspace::sharedWorkspace().respondsToSelector(
            sel!(setDefaultApplicationAtURL:toOpenURLsWithScheme:completionHandler:),
        ) {
            self.finish_default(Some(
                "This version of macOS cannot set the default browser from the app.",
            ));
            return;
        }

        let app_url = NSBundle::mainBundle().bundleURL();
        let completion = RcBlock::new(move |error: *mut NSError| {
            // The error pointer belongs to AppKit and is only used inside its completion callback.
            let error =
                unsafe { error.as_ref() }.map(|error| error.localizedDescription().to_string());
            DispatchQueue::main().exec_async(move || {
                let Some(mtm) = MainThreadMarker::new() else {
                    return;
                };
                let app = NSApplication::sharedApplication(mtm);
                // run() installs a Delegate and keeps it alive for the duration of the event loop.
                let delegate: Option<Retained<Delegate>> = unsafe { msg_send![&app, delegate] };
                if let Some(delegate) = delegate {
                    if error.is_some() {
                        delegate.finish_default(error.as_deref());
                    } else if default_schemes()[usize::from(scheme == "https")] {
                        delegate.set_next_scheme();
                    } else {
                        delegate.finish_default(Some("macOS did not apply the requested change."));
                    }
                }
            });
        });
        NSWorkspace::sharedWorkspace()
            .setDefaultApplicationAtURL_toOpenURLsWithScheme_completionHandler(
                &app_url,
                &ns(scheme),
                Some(&completion),
            );
    }

    fn finish_default(&self, error: Option<&str>) {
        self.ivars().setting_default.set(false);
        self.refresh_default_status(error);
    }
}

fn install_menu(app: &NSApplication) {
    let mtm = app.mtm();
    let main = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(""));
    for (title, commands) in [
        (
            "Link Router",
            &[
                ("Close Settings", sel!(performClose:), "w"),
                ("Quit Link Router", sel!(terminate:), "q"),
            ][..],
        ),
        (
            "Edit",
            &[
                ("Undo", sel!(undo:), "z"),
                ("Cut", sel!(cut:), "x"),
                ("Copy", sel!(copy:), "c"),
                ("Paste", sel!(paste:), "v"),
                ("Select All", sel!(selectAll:), "a"),
            ][..],
        ),
    ] {
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(title));
        // AppKit sends these standard actions to the current responder.
        let parent = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &ns(title),
                None,
                &ns(""),
            )
        };
        for &(label, action, shortcut) in commands {
            let item = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(mtm),
                    &ns(label),
                    Some(action),
                    &ns(shortcut),
                )
            };
            menu.addItem(&item);
        }
        parent.setSubmenu(Some(&menu));
        main.addItem(&parent);
    }
    app.setMainMenu(Some(&main));
}

fn default_schemes() -> [bool; 2] {
    let this_app = NSBundle::mainBundle().bundleURL().path();
    let workspace = NSWorkspace::sharedWorkspace();
    ["http://example.com", "https://example.com"].map(|probe| {
        NSURL::URLWithString(&ns(probe))
            .and_then(|probe| workspace.URLForApplicationToOpenURL(&probe))
            .and_then(|handler| handler.path())
            .is_some_and(|handler| {
                this_app
                    .as_ref()
                    .is_some_and(|path| path.isEqualToString(&handler))
            })
    })
}

pub fn run() -> Result<()> {
    let main_thread = MainThreadMarker::new().ok_or("AppKit requires the main thread")?;
    let app = NSApplication::sharedApplication(main_thread);
    let delegate = Delegate::alloc(main_thread).set_ivars(AppState::default());
    // NSObject's initializer takes ownership of the allocated instance and initializes it.
    let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.run();
    Ok(())
}

fn open_urls(urls: &NSArray<NSURL>) -> Result<()> {
    let config = Config::load(&config_path()?)?;
    let mut errors = Vec::new();
    for url in urls.to_vec() {
        let result = url
            .absoluteString()
            .ok_or_else(|| "macOS didn’t provide an absolute URL".into())
            .and_then(|value| config.route(&value.to_string()))
            .and_then(launch);
        if let Err(error) = result {
            errors.push(error.to_string());
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n").into())
    }
}

fn launch(route: Route<'_>) -> Result<()> {
    let output = Command::new("/usr/bin/open")
        .args(["-n", "-b", route.bundle_id, "--args"])
        .arg(format!("--profile-directory={}", route.profile_directory))
        .arg(route.url.as_str())
        .output()?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Couldn’t start {}. {}", route.bundle_id, detail.trim()).into());
    }
    Ok(())
}
