use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+Chain")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "Chain", feature = "BeatmapSaveDataVersion4+Chain")]
    struct Chain {
        fields {
            pub tx: i32,
            pub ty: i32,
            pub c: i32,
            pub s: f32,
        }
    }
}
