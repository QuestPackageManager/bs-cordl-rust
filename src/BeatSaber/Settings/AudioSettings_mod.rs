use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+AudioSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "AudioSettings", feature = "BeatSaber+Settings+AudioSettings")]
    struct AudioSettings {
        fields {
            pub volume: f32,
            pub ambientVolumeScale: f32,
            pub latency: f32,
            pub overrideLatency: bool,
        }
    }
}
