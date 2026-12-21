use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+BasicEventData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "BasicEventData", feature = "BeatmapSaveDataVersion3+BasicEventData")]
    class BasicEventData: crate::BeatmapSaveDataVersion3::BeatmapSaveDataItem, fields_at = 0x14 {
        fields {
            pub et: crate::BeatmapSaveDataCommon::BeatmapEventType,
            pub i: i32,
            pub f: f32,
        }
        methods {
            ctor fn New(beat: f32, eventType: crate::BeatmapSaveDataCommon::BeatmapEventType, value: i32, floatValue: f32);
            inst fn _ctor(beat: f32, eventType: crate::BeatmapSaveDataCommon::BeatmapEventType, value: i32, floatValue: f32) = ".ctor";
            inst fn get_eventType() -> crate::BeatmapSaveDataCommon::BeatmapEventType;
            inst fn get_floatValue() -> f32;
            inst fn get_value() -> i32;
        }
    }
}
