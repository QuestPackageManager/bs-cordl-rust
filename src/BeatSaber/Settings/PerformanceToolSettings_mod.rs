use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+PerformanceToolSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "PerformanceToolSettings", feature = "BeatSaber+Settings+PerformanceToolSettings")]
    struct PerformanceToolSettings {
        fields {
            pub recordFps: bool,
            pub showFps: bool,
            pub showMemory: bool,
            pub saveScreenshot: bool,
        }
    }
}
