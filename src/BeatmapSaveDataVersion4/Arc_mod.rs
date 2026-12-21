use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+Arc")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "Arc", feature = "BeatmapSaveDataVersion4+Arc")]
    struct Arc {
        fields {
            pub m: f32,
            pub tm: f32,
            pub a: crate::BeatmapSaveDataCommon::SliderMidAnchorMode,
        }
    }
}
