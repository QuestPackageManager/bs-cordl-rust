use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxBaseData")]
cordl_type! {
    #[il2cpp("", "FloatFxBaseData", feature = "FloatFxBaseData")]
    class FloatFxBaseData: crate::GlobalNamespace::FxBaseData {
        fields {
            pub value: f32,
            pub easeType: crate::GlobalNamespace::EaseType,
        }
        methods {
            ctor fn New(beat: f32, usePreviousEventValue: bool, value: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn _ctor(beat: f32, usePreviousEventValue: bool, value: f32, easeType: crate::GlobalNamespace::EaseType) = ".ctor";
        }
    }
}
