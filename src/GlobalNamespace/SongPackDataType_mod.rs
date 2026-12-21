use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongPackDataType")]
cordl_type! {
    #[il2cpp("", "SongPackDataType")]
    enum SongPackDataType: i32 {
        All = 2i32,
        MultipleBeatmapLevelsPack = 1i32,
        SingleBeatmapLevelPack = 0i32,
    }
}
