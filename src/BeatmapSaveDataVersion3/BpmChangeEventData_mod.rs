use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+BpmChangeEventData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "BpmChangeEventData", feature = "BeatmapSaveDataVersion3+BpmChangeEventData")]
    class BpmChangeEventData: crate::BeatmapSaveDataVersion3::BeatmapSaveDataItem, fields_at = 0x14 {
        fields {
            pub m: f32,
        }
        methods {
            ctor fn New(beat: f32, bpm: f32);
            inst fn _ctor(beat: f32, bpm: f32) = ".ctor";
            inst fn get_bpm() -> f32;
        }
    }
}
