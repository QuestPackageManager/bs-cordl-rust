use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightTranslationBaseData")]
cordl_type! {
    #[il2cpp("", "LightTranslationBaseData", feature = "LightTranslationBaseData")]
    class LightTranslationBaseData: __il::Il2CppObject {
        fields {
            pub beat: f32,
            pub usePreviousEventTranslationValue: bool,
            pub easeType: crate::GlobalNamespace::EaseType,
            pub translation: f32,
        }
        methods {
            ctor fn New(beat: f32, usePreviousEventTranslationValue: bool, easeType: crate::GlobalNamespace::EaseType, translation: f32);
            inst fn _ctor(beat: f32, usePreviousEventTranslationValue: bool, easeType: crate::GlobalNamespace::EaseType, translation: f32) = ".ctor";
        }
    }
}
