//! The icons beside the words of the buttons, from Lucide by way of GPUI Kit. The names here are the only ones the
//! program carries: a `Glyph` that is not in the list does not compile, so a button never shows a blank.

use gpui_kit::assets::{Assets, IconName, IconNamed};
use gpui_kit::{AssetSource, Result, SharedString};
use std::borrow::Cow;

macro_rules! glyphs {
    ($($name:ident),* $(,)?) => {
        gpui_kit::assets::icon_assets!(Embedded, [$($name),*]);

        // Some are for buttons that one system does not have.
        #[allow(dead_code)]
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum Glyph {
            $($name),*
        }

        impl IconNamed for Glyph {
            fn path(self) -> SharedString {
                match self {
                    $(Self::$name => IconName::$name.path()),*
                }
            }
        }
    };
}

glyphs!(
    Download, Folder, Globe, ListPlus, Pencil, Play, Plus, RotateCw, Settings, Trash
);

/// The icons of the buttons, and then those the component library draws by itself.
pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match Embedded.load(path)? {
            Some(bytes) => Ok(Some(bytes)),
            None => Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = Assets.list(path)?;
        paths.extend(Embedded.list(path)?);
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}
