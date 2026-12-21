use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+LightColorEventBox")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "LightColorEventBox", feature = "BeatmapSaveDataVersion4+LightColorEventBox")]
    struct LightColorEventBox {
        fields {
            pub w: f32,
            pub d: crate::BeatmapSaveDataCommon::DistributionParamType,
            pub s: f32,
            pub t: crate::BeatmapSaveDataCommon::DistributionParamType,
            pub b: i32,
            pub e: crate::BeatmapSaveDataCommon::EaseType,
        }
    }
}
