use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+DebugSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "DebugSettings", feature = "BeatSaber+Settings+DebugSettings")]
    struct DebugSettings {
        fields {
            pub showBeatmapLevelVersion: bool,
            pub disableVRTrackingInAutoplayPS4: bool,
        }
    }
}
