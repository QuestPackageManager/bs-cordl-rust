use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+ColorNoteData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "ColorNoteData", feature = "BeatmapSaveDataVersion3+ColorNoteData")]
    class ColorNoteData: crate::BeatmapSaveDataVersion3::BeatmapSaveDataItem, fields_at = 0x14 {
        fields {
            pub x: i32,
            pub y: i32,
            pub a: i32,
            pub c: crate::BeatmapSaveDataCommon::NoteColorType,
            pub d: crate::BeatmapSaveDataCommon::NoteCutDirection,
        }
        methods {
            ctor fn New(beat: f32, line: i32, layer: i32, color: crate::BeatmapSaveDataCommon::NoteColorType, cutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, angleOffset: i32);
            inst fn _ctor(beat: f32, line: i32, layer: i32, color: crate::BeatmapSaveDataCommon::NoteColorType, cutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, angleOffset: i32) = ".ctor";
            inst fn get_angleOffset() -> i32;
            inst fn get_color() -> crate::BeatmapSaveDataCommon::NoteColorType;
            inst fn get_cutDirection() -> crate::BeatmapSaveDataCommon::NoteCutDirection;
            inst fn get_layer() -> i32;
            inst fn get_line() -> i32;
        }
    }
}
