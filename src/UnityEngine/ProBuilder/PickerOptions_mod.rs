use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+PickerOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "PickerOptions", feature = "UnityEngine+ProBuilder+PickerOptions")]
    struct PickerOptions {
        fields {
            pub _depthTest_k__BackingField: bool,
            pub _rectSelectMode_k__BackingField: crate::UnityEngine::ProBuilder::RectSelectMode,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PickerOptions1(other: crate::UnityEngine::ProBuilder::PickerOptions) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn get_Default() -> crate::UnityEngine::ProBuilder::PickerOptions;
            inst fn get_depthTest() -> bool;
            inst fn get_rectSelectMode() -> crate::UnityEngine::ProBuilder::RectSelectMode;
            static fn op_Equality(a: crate::UnityEngine::ProBuilder::PickerOptions, b: crate::UnityEngine::ProBuilder::PickerOptions) -> bool;
            static fn op_Inequality(a: crate::UnityEngine::ProBuilder::PickerOptions, b: crate::UnityEngine::ProBuilder::PickerOptions) -> bool;
            inst fn set_depthTest(value: bool);
            inst fn set_rectSelectMode(value: crate::UnityEngine::ProBuilder::RectSelectMode);
        }
    }
}
