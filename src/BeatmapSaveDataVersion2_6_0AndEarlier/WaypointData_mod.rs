use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion2_6_0AndEarlier+WaypointData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion2_6_0AndEarlier", "WaypointData", feature = "BeatmapSaveDataVersion2_6_0AndEarlier+WaypointData")]
    class WaypointData: crate::BeatmapSaveDataVersion2_6_0AndEarlier::BeatmapSaveDataItem {
        fields {
            pub _time: f32,
            pub _lineIndex: i32,
            pub _lineLayer: crate::BeatmapSaveDataCommon::NoteLineLayer,
            pub _offsetDirection: crate::BeatmapSaveDataCommon::OffsetDirection,
        }
        methods {
            ctor fn New(_cordl_time: f32, lineIndex: i32, lineLayer: crate::BeatmapSaveDataCommon::NoteLineLayer, offsetDirection: crate::BeatmapSaveDataCommon::OffsetDirection);
            inst fn _ctor(_cordl_time: f32, lineIndex: i32, lineLayer: crate::BeatmapSaveDataCommon::NoteLineLayer, offsetDirection: crate::BeatmapSaveDataCommon::OffsetDirection) = ".ctor";
            inst fn get_lineIndex() -> i32;
            inst fn get_lineLayer() -> crate::BeatmapSaveDataCommon::NoteLineLayer;
            inst fn get_offsetDirection() -> crate::BeatmapSaveDataCommon::OffsetDirection;
            virtual(7) fn get_time() -> f32;
        }
    }
}
