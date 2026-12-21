use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+RotationEventData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "RotationEventData", feature = "BeatmapSaveDataVersion3+RotationEventData")]
    class RotationEventData: crate::BeatmapSaveDataVersion3::BeatmapSaveDataItem, fields_at = 0x14 {
        fields {
            pub e: crate::BeatmapSaveDataCommon::ExecutionTime,
            pub r: f32,
        }
        methods {
            ctor fn New(beat: f32, executionTime: crate::BeatmapSaveDataCommon::ExecutionTime, rotation: f32);
            inst fn _ctor(beat: f32, executionTime: crate::BeatmapSaveDataCommon::ExecutionTime, rotation: f32) = ".ctor";
            inst fn get_executionTime() -> crate::BeatmapSaveDataCommon::ExecutionTime;
            inst fn get_rotation() -> f32;
        }
    }
}
