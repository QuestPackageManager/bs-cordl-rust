use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+LightTranslationEventBox")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "LightTranslationEventBox", feature = "BeatmapSaveDataVersion4+LightTranslationEventBox")]
    struct LightTranslationEventBox {
        fields {
            pub w: f32,
            pub d: crate::BeatmapSaveDataCommon::DistributionParamType,
            pub s: f32,
            pub t: crate::BeatmapSaveDataCommon::DistributionParamType,
            pub b: i32,
            pub e: crate::BeatmapSaveDataCommon::EaseType,
            pub a: crate::BeatmapSaveDataCommon::Axis,
            pub f: i32,
        }
    }
}
