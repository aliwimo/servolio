use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

pub const APP_ICON_PATH: &str = "app/icon.png";

const APP_ICON_128: &[u8] = include_bytes!("../assets/icon/128-icon.png");

#[cfg(target_os = "macos")]
const APP_ICON_512: &[u8] = include_bytes!("../assets/icon/512-icon.png");

/// Combines Servolio's embedded app icons with `gpui_kit::assets::Assets`.
pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == APP_ICON_PATH {
            return Ok(Some(Cow::Borrowed(APP_ICON_128)));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut items = gpui_kit::assets::Assets.list(path)?;
        if path.is_empty() || path == "app" {
            items.push(APP_ICON_PATH.into());
        }
        Ok(items)
    }
}

/// Sets the macOS Dock & App Switcher icon at runtime (for `cargo run` and bundled builds).
#[cfg(target_os = "macos")]
pub fn set_macos_dock_icon() {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;

    if let Some(mtm) = MainThreadMarker::new() {
        let data = NSData::with_bytes(APP_ICON_512);
        if let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) {
            let app = NSApplication::sharedApplication(mtm);
            unsafe {
                app.setApplicationIconImage(Some(&image));
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn set_macos_dock_icon() {}
