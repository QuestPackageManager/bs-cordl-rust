use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+FxEventBox")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "FxEventBox", feature = "BeatmapSaveDataVersion4+FxEventBox")]
    struct FxEventBox {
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
