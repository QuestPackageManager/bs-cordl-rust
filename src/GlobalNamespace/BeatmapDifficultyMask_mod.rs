use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDifficultyMask")]
cordl_type! {
    #[il2cpp("", "BeatmapDifficultyMask")]
    enum BeatmapDifficultyMask: u8 {
        All = 31u8,
        Easy = 1u8,
        Expert = 8u8,
        ExpertPlus = 16u8,
        Hard = 4u8,
        Normal = 2u8,
    }
}
