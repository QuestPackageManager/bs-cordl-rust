use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+BeatmapLevelSaveDataUtils")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "BeatmapLevelSaveDataUtils", feature = "BeatmapDataLoaderVersion4+BeatmapLevelSaveDataUtils")]
    class BeatmapLevelSaveDataUtils: __il::Il2CppObject {
        methods {
            static fn MigrateBeatmapLevelSaveData(beatmapLevelSaveData: __il::Gc<crate::BeatmapLevelSaveDataVersion4::BeatmapLevelSaveData>);
        }
    }
}
