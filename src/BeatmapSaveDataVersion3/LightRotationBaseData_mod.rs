use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+LightRotationBaseData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "LightRotationBaseData", feature = "BeatmapSaveDataVersion3+LightRotationBaseData")]
    class LightRotationBaseData: __il::Il2CppObject {
        fields {
            pub b: f32,
            pub p: i32,
            pub e: crate::BeatmapSaveDataCommon::EaseType,
            pub l: i32,
            pub r: f32,
            pub o: crate::BeatmapSaveDataCommon::RotationDirection,
        }
        methods {
            ctor fn New(beat: f32, usePreviousEventRotationValue: bool, easeType: crate::BeatmapSaveDataCommon::EaseType, loopsCount: i32, rotation: f32, rotationDirection: crate::BeatmapSaveDataCommon::RotationDirection);
            inst fn _ctor(beat: f32, usePreviousEventRotationValue: bool, easeType: crate::BeatmapSaveDataCommon::EaseType, loopsCount: i32, rotation: f32, rotationDirection: crate::BeatmapSaveDataCommon::RotationDirection) = ".ctor";
            inst fn get_beat() -> f32;
            inst fn get_easeType() -> crate::BeatmapSaveDataCommon::EaseType;
            inst fn get_loopsCount() -> i32;
            inst fn get_rotation() -> f32;
            inst fn get_rotationDirection() -> crate::BeatmapSaveDataCommon::RotationDirection;
            inst fn get_usePreviousEventRotationValue() -> bool;
        }
    }
}
