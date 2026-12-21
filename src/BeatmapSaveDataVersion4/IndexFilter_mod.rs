use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+IndexFilter")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "IndexFilter", feature = "BeatmapSaveDataVersion4+IndexFilter")]
    struct IndexFilter {
        fields {
            pub f: crate::BeatmapSaveDataCommon::IndexFilterType,
            pub p: i32,
            pub t: i32,
            pub r: i32,
            pub c: i32,
            pub n: crate::BeatmapSaveDataCommon::IndexFilterRandomType,
            pub s: i32,
            pub l: f32,
            pub d: crate::BeatmapSaveDataCommon::IndexFilterLimitAlsoAffectsType,
        }
    }
}
