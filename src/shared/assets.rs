use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

pub const APP_ICON_PATH: &str = "app/icon.png";

const APP_ICON_128: &[u8] = include_bytes!("../assets/icon/128-icon.png");

#[cfg(target_os = "macos")]
const APP_ICON_512: &[u8] = include_bytes!("../assets/icon/512-icon.png");

gpui_kit::assets::icon_assets!(
    ExtraIcons,
    [
        Activity,
        ArrowLeft,
        ArrowLeftRight,
        ArrowRight,
        ArrowUpDown,
        Boxes,
        ChevronDown,
        ChevronUp,
        CircleCheck,
        CirclePlay,
        CircleStop,
        Clock,
        Close,
        Code,
        Command,
        Contrast,
        Copy,
        CornerDownLeft,
        Cylinder,
        Database,
        ExternalLink,
        Globe,
        Laptop,
        Link2Off,
        ListChecks,
        Network,
        Pencil,
        Play,
        Pin,
        PinOff,
        PlugZap,
        Plus,
        RefreshCw,
        RotateCcw,
        Save,
        Server,
        Square,
        SquareStop,
        Terminal,
        Trash,
        Zap,
    ]
);

/// Combines Servolio's embedded app icons with `gpui_kit::assets::Assets` and `ExtraIcons`.
pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == APP_ICON_PATH {
            return Ok(Some(Cow::Borrowed(APP_ICON_128)));
        }
        if let Some(bytes) = ExtraIcons.load(path)? {
            return Ok(Some(bytes));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut items = gpui_kit::assets::Assets.list(path)?;
        items.extend(ExtraIcons.list(path)?);
        if path.is_empty() || path == "app" {
            items.push(APP_ICON_PATH.into());
        }
        items.sort();
        items.dedup();
        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::assets::IconName;

    #[test]
    fn test_sidebar_and_header_icons_exist_in_assets() {
        for icon in [
            IconName::Activity,
            IconName::ArrowLeft,
            IconName::ArrowLeftRight,
            IconName::ArrowRight,
            IconName::ArrowUpDown,
            IconName::Boxes,
            IconName::ChevronDown,
            IconName::ChevronUp,
            IconName::CircleCheck,
            IconName::CirclePlay,
            IconName::Clock,
            IconName::Close,
            IconName::Code,
            IconName::Command,
            IconName::Contrast,
            IconName::Copy,
            IconName::Cylinder,
            IconName::Database,
            IconName::ExternalLink,
            IconName::Globe,
            IconName::Laptop,
            IconName::Link2Off,
            IconName::ListChecks,
            IconName::Network,
            IconName::Pencil,
            IconName::Play,
            IconName::Pin,
            IconName::PinOff,
            IconName::PlugZap,
            IconName::Plus,
            IconName::RefreshCw,
            IconName::RotateCcw,
            IconName::Save,
            IconName::Server,
            IconName::LayoutDashboard,
            IconName::Folder,
            IconName::FolderOpen,
            IconName::Square,
            IconName::SquareTerminal,
            IconName::Settings,
            IconName::Search,
            IconName::Trash,
            IconName::Zap,
        ] {
            let path = icon.path();
            assert!(
                AppAssets.load(path.as_ref()).ok().flatten().is_some(),
                "Icon {:?} ({}) missing from AppAssets",
                icon,
                path
            );
        }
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
