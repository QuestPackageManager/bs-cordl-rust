use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+LightRotationEvent")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "LightRotationEvent", feature = "BeatmapSaveDataVersion4+LightRotationEvent")]
    struct LightRotationEvent {
        fields {
            pub p: i32,
            pub e: crate::BeatmapSaveDataCommon::EaseType,
            pub l: i32,
            pub r: f32,
            pub d: crate::BeatmapSaveDataCommon::RotationDirection,
        }
    }
}
