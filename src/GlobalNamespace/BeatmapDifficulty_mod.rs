use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDifficulty")]
cordl_type! {
    #[il2cpp("", "BeatmapDifficulty")]
    enum BeatmapDifficulty: i32 {
        Easy = 0i32,
        Expert = 3i32,
        ExpertPlus = 4i32,
        Hard = 2i32,
        Normal = 1i32,
    }
}
