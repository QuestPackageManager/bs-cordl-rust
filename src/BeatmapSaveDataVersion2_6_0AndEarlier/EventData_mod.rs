use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion2_6_0AndEarlier+EventData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion2_6_0AndEarlier", "EventData", feature = "BeatmapSaveDataVersion2_6_0AndEarlier+EventData")]
    class EventData: crate::BeatmapSaveDataVersion2_6_0AndEarlier::BeatmapSaveDataItem {
        fields {
            pub _time: f32,
            pub _type: crate::BeatmapSaveDataCommon::BeatmapEventType,
            pub _value: i32,
            pub _floatValue: f32,
        }
        methods {
            ctor fn New(_cordl_time: f32, _cordl_type: crate::BeatmapSaveDataCommon::BeatmapEventType, value: i32, floatValue: f32);
            inst fn _ctor(_cordl_time: f32, _cordl_type: crate::BeatmapSaveDataCommon::BeatmapEventType, value: i32, floatValue: f32) = ".ctor";
            inst fn get_floatValue() -> f32;
            virtual(7) fn get_time() -> f32;
            inst fn get_type() -> crate::BeatmapSaveDataCommon::BeatmapEventType;
            inst fn get_value() -> i32;
        }
    }
}
