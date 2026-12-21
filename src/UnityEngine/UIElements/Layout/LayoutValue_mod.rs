use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutValue")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutValue", feature = "UnityEngine+UIElements+Layout+LayoutValue")]
    struct LayoutValue {
        fields {
            pub value: f32,
            pub unit: crate::UnityEngine::UIElements::Layout::LayoutUnit,
        }
        methods {
            static fn Auto() -> crate::UnityEngine::UIElements::Layout::LayoutValue;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_LayoutValue0(other: crate::UnityEngine::UIElements::Layout::LayoutValue) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Percent(value: f32) -> crate::UnityEngine::UIElements::Layout::LayoutValue;
            static fn Point(value: f32) -> crate::UnityEngine::UIElements::Layout::LayoutValue;
            static fn Undefined() -> crate::UnityEngine::UIElements::Layout::LayoutValue;
            inst fn get_Unit() -> crate::UnityEngine::UIElements::Layout::LayoutUnit;
            inst fn get_Value() -> f32;
            static fn op_Implicit(value: f32) -> crate::UnityEngine::UIElements::Layout::LayoutValue;
        }
    }
}
