use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelOrPackIdFilter")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelOrPackIdFilter")]
    enum BeatmapLevelOrPackIdFilter: i32 {
        All = 7i32,
        AllNonEmpty = 3i32,
        Empty = 4i32,
        Levels = 2i32,
        Packs = 1i32,
    }
}
