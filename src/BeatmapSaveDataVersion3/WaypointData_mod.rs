use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+WaypointData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "WaypointData", feature = "BeatmapSaveDataVersion3+WaypointData")]
    class WaypointData: crate::BeatmapSaveDataVersion3::BeatmapSaveDataItem, fields_at = 0x14 {
        fields {
            pub x: i32,
            pub y: i32,
            pub d: crate::BeatmapSaveDataCommon::OffsetDirection,
        }
        methods {
            ctor fn New(beat: f32, line: i32, layer: i32, offsetDirection: crate::BeatmapSaveDataCommon::OffsetDirection);
            inst fn _ctor(beat: f32, line: i32, layer: i32, offsetDirection: crate::BeatmapSaveDataCommon::OffsetDirection) = ".ctor";
            inst fn get_layer() -> i32;
            inst fn get_line() -> i32;
            inst fn get_offsetDirection() -> crate::BeatmapSaveDataCommon::OffsetDirection;
        }
    }
}
