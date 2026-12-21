use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+ObstacleData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "ObstacleData", feature = "BeatmapSaveDataVersion3+ObstacleData")]
    class ObstacleData: crate::BeatmapSaveDataVersion3::BeatmapSaveDataItem, fields_at = 0x14 {
        fields {
            pub x: i32,
            pub y: i32,
            pub d: f32,
            pub w: i32,
            pub h: i32,
        }
        methods {
            ctor fn New(beat: f32, line: i32, layer: i32, duration: f32, width: i32, height: i32);
            inst fn _ctor(beat: f32, line: i32, layer: i32, duration: f32, width: i32, height: i32) = ".ctor";
            inst fn get_duration() -> f32;
            inst fn get_height() -> i32;
            inst fn get_layer() -> i32;
            inst fn get_line() -> i32;
            inst fn get_width() -> i32;
        }
    }
}
