use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+FloatFxEventBaseData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "FloatFxEventBaseData", feature = "BeatmapSaveDataVersion3+FloatFxEventBaseData")]
    class FloatFxEventBaseData: __il::Il2CppObject {
        fields {
            pub b: f32,
            pub p: i32,
            pub v: f32,
            pub i: crate::BeatmapSaveDataCommon::EaseType,
        }
        methods {
            ctor fn New(beat: f32, usePreviousEventValue: bool, value: f32, easeType: crate::BeatmapSaveDataCommon::EaseType);
            inst fn _ctor(beat: f32, usePreviousEventValue: bool, value: f32, easeType: crate::BeatmapSaveDataCommon::EaseType) = ".ctor";
            inst fn get_beat() -> f32;
            inst fn get_easeType() -> crate::BeatmapSaveDataCommon::EaseType;
            inst fn get_usePreviousEventValue() -> bool;
            inst fn get_value() -> f32;
        }
    }
}
