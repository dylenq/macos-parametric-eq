use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationOptions, NSApplicationActivationPolicy, NSRunningApplication,
    NSWorkspace,
};
use objc2_foundation::{NSString, NSURL};

/// The newest release, where an update is downloaded. EQ itself makes no network
/// connections: it opens this page in the browser.
pub const RELEASES_URL: &str = "https://github.com/dylenq/macos-parametric-eq/releases/latest";
pub const WEBSITE_URL: &str = "https://dylenq.github.io/macos-parametric-eq/";
pub const NEW_ISSUE_URL: &str = "https://github.com/dylenq/macos-parametric-eq/issues/new";
/// The notices file online, for a build that is not in a bundle.
pub const NOTICES_URL: &str =
    "https://github.com/dylenq/macos-parametric-eq/blob/main/THIRD-PARTY-NOTICES.txt";
/// Privacy & Security > Screen & System Audio Recording in System Settings, where EQ is
/// allowed to capture system audio.
pub const AUDIO_PRIVACY_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_AudioCapture";

fn app() -> Option<objc2::rc::Retained<NSApplication>> {
    MainThreadMarker::new().map(NSApplication::sharedApplication)
}

/// Opens a web page in the browser, or a System Settings pane from its URL. False if
/// nothing could open it.
pub fn open_url(url: &str) -> bool {
    NSURL::URLWithString(&NSString::from_str(url))
        .is_some_and(|url| NSWorkspace::sharedWorkspace().openURL(&url))
}

/// Opens the license notices that scripts/bundle.sh puts in the app. False if they are not there.
pub fn open_notices() -> bool {
    let path = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.parent()?.join("Resources/THIRD-PARTY-NOTICES.txt")))
        .filter(|path| path.is_file());
    let Some(path) = path.as_deref().and_then(|path| path.to_str()) else {
        return false;
    };
    let url = NSURL::fileURLWithPath(&NSString::from_str(path));
    NSWorkspace::sharedWorkspace().openURL(&url)
}

/// Hides EQ the way ⌘H does, handing the foreground to the app behind it.
pub fn hide() {
    if let Some(app) = app() {
        app.hide(None);
    }
}

/// Brings EQ to the foreground.
pub fn activate() {
    if let Some(app) = app() {
        app.activate();
    }
}

/// Puts EQ in the Dock and the app switcher, or takes it out of both. False if macOS refused.
pub fn set_in_dock(shown: bool) -> bool {
    let policy = match shown {
        true => NSApplicationActivationPolicy::Regular,
        false => NSApplicationActivationPolicy::Accessory,
    };
    app().is_some_and(|app| app.setActivationPolicy(policy))
}

/// True while EQ is the foreground app, as it becomes when its Dock icon is clicked.
pub fn is_active() -> bool {
    app().is_some_and(|app| app.isActive())
}

/// Brings forward another running copy of EQ, which shows its window if it was closed.
pub fn activate_other_instance() {
    let current = NSRunningApplication::currentApplication();
    let Some(id) = current.bundleIdentifier() else {
        return;
    };
    for other in NSRunningApplication::runningApplicationsWithBundleIdentifier(&id) {
        if other != current {
            other.activateWithOptions(NSApplicationActivationOptions::empty());
        }
    }
}
