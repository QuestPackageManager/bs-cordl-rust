use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion2_6_0AndEarlier+ObstacleData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion2_6_0AndEarlier", "ObstacleData", feature = "BeatmapSaveDataVersion2_6_0AndEarlier+ObstacleData")]
    class ObstacleData: crate::BeatmapSaveDataVersion2_6_0AndEarlier::BeatmapSaveDataItem {
        fields {
            pub _time: f32,
            pub _lineIndex: i32,
            pub _type: crate::BeatmapSaveDataVersion2_6_0AndEarlier::ObstacleType,
            pub _duration: f32,
            pub _width: i32,
        }
        methods {
            ctor fn New(_cordl_time: f32, lineIndex: i32, _cordl_type: crate::BeatmapSaveDataVersion2_6_0AndEarlier::ObstacleType, duration: f32, width: i32);
            inst fn _ctor(_cordl_time: f32, lineIndex: i32, _cordl_type: crate::BeatmapSaveDataVersion2_6_0AndEarlier::ObstacleType, duration: f32, width: i32) = ".ctor";
            inst fn get_duration() -> f32;
            inst fn get_lineIndex() -> i32;
            virtual(7) fn get_time() -> f32;
            inst fn get_type() -> crate::BeatmapSaveDataVersion2_6_0AndEarlier::ObstacleType;
            inst fn get_width() -> i32;
        }
    }
}
