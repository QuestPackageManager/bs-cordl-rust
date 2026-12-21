use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlaymodeOptions")]
cordl_type! {
    #[il2cpp("", "PlaymodeOptions")]
    enum PlaymodeOptions: i32 {
        AutoPilot = 4i32,
        Default = 1i32,
        Playback = 2i32,
        Recording = 3i32,
    }
}
