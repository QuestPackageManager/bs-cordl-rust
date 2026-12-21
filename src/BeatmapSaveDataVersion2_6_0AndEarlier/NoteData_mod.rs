use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion2_6_0AndEarlier+NoteData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion2_6_0AndEarlier", "NoteData", feature = "BeatmapSaveDataVersion2_6_0AndEarlier+NoteData")]
    class NoteData: crate::BeatmapSaveDataVersion2_6_0AndEarlier::BeatmapSaveDataItem {
        fields {
            pub _time: f32,
            pub _lineIndex: i32,
            pub _lineLayer: crate::BeatmapSaveDataCommon::NoteLineLayer,
            pub _type: crate::BeatmapSaveDataVersion2_6_0AndEarlier::NoteType,
            pub _cutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection,
        }
        methods {
            ctor fn New(_cordl_time: f32, lineIndex: i32, lineLayer: crate::BeatmapSaveDataCommon::NoteLineLayer, _cordl_type: crate::BeatmapSaveDataVersion2_6_0AndEarlier::NoteType, cutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection);
            inst fn _ctor(_cordl_time: f32, lineIndex: i32, lineLayer: crate::BeatmapSaveDataCommon::NoteLineLayer, _cordl_type: crate::BeatmapSaveDataVersion2_6_0AndEarlier::NoteType, cutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection) = ".ctor";
            inst fn get_cutDirection() -> crate::BeatmapSaveDataCommon::NoteCutDirection;
            inst fn get_lineIndex() -> i32;
            inst fn get_lineLayer() -> crate::BeatmapSaveDataCommon::NoteLineLayer;
            virtual(7) fn get_time() -> f32;
            inst fn get_type() -> crate::BeatmapSaveDataVersion2_6_0AndEarlier::NoteType;
        }
    }
}
