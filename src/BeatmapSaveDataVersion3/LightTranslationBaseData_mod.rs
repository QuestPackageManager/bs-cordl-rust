use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+LightTranslationBaseData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "LightTranslationBaseData", feature = "BeatmapSaveDataVersion3+LightTranslationBaseData")]
    class LightTranslationBaseData: __il::Il2CppObject {
        fields {
            pub b: f32,
            pub p: i32,
            pub e: crate::BeatmapSaveDataCommon::EaseType,
            pub t: f32,
        }
        methods {
            ctor fn New(beat: f32, usePreviousEventTranslationValue: bool, easeType: crate::BeatmapSaveDataCommon::EaseType, translation: f32);
            inst fn _ctor(beat: f32, usePreviousEventTranslationValue: bool, easeType: crate::BeatmapSaveDataCommon::EaseType, translation: f32) = ".ctor";
            inst fn get_beat() -> f32;
            inst fn get_easeType() -> crate::BeatmapSaveDataCommon::EaseType;
            inst fn get_translation() -> f32;
            inst fn get_usePreviousEventTranslationValue() -> bool;
        }
    }
}
