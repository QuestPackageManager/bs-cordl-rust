use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+WindowSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "WindowSettings", feature = "BeatSaber+Settings+WindowSettings")]
    struct WindowSettings {
        fields {
            pub fullscreen: bool,
            pub resolution: crate::Unity::Mathematics::int2,
        }
    }
}
