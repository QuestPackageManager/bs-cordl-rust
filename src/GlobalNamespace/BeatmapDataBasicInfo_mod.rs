use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataBasicInfo")]
cordl_type! {
    #[il2cpp("", "BeatmapDataBasicInfo", feature = "BeatmapDataBasicInfo")]
    class BeatmapDataBasicInfo: __il::Il2CppObject {
        fields {
            pub _numberOfLines_k__BackingField: i32,
            pub _cuttableNotesCount_k__BackingField: i32,
            pub _cuttableScoringObjectsCount_k__BackingField: i32,
            pub _obstaclesCount_k__BackingField: i32,
            pub _bombsCount_k__BackingField: i32,
        }
        methods {
            ctor fn New(numberOfLines: i32, cuttableNotesCount: i32, cuttableScoringObjectsCount: i32, obstaclesCount: i32, bombsCount: i32);
            inst fn _ctor(numberOfLines: i32, cuttableNotesCount: i32, cuttableScoringObjectsCount: i32, obstaclesCount: i32, bombsCount: i32) = ".ctor";
            inst fn get_bombsCount() -> i32;
            inst fn get_cuttableNotesCount() -> i32;
            inst fn get_cuttableScoringObjectsCount() -> i32;
            inst fn get_numberOfLines() -> i32;
            inst fn get_obstaclesCount() -> i32;
        }
    }
}
