use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+BombNoteData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "BombNoteData", feature = "BeatmapSaveDataVersion3+BombNoteData")]
    class BombNoteData: crate::BeatmapSaveDataVersion3::BeatmapSaveDataItem, fields_at = 0x14 {
        fields {
            pub x: i32,
            pub y: i32,
        }
        methods {
            ctor fn New(beat: f32, line: i32, layer: i32);
            inst fn _ctor(beat: f32, line: i32, layer: i32) = ".ctor";
            inst fn get_layer() -> i32;
            inst fn get_line() -> i32;
        }
    }
}
