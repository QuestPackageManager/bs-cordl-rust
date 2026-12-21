use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+FloatFxEvent")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "FloatFxEvent", feature = "BeatmapSaveDataVersion4+FloatFxEvent")]
    struct FloatFxEvent {
        fields {
            pub p: i32,
            pub e: crate::BeatmapSaveDataCommon::EaseType,
            pub v: f32,
        }
    }
}
