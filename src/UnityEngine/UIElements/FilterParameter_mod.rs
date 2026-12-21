use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FilterParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FilterParameter", feature = "UnityEngine+UIElements+FilterParameter")]
    struct FilterParameter {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::FilterParameter>,
        }
        fields {
            pub m_Type: crate::UnityEngine::UIElements::FilterParameterType,
            pub m_FloatValue: f32,
            pub m_ColorValue: crate::UnityEngine::Color,
        }
        methods {
            inst fn Equals_FilterParameter1(other: crate::UnityEngine::UIElements::FilterParameter) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_colorValue() -> crate::UnityEngine::Color;
            inst fn get_floatValue() -> f32;
            inst fn get_type() -> crate::UnityEngine::UIElements::FilterParameterType;
            static fn op_Equality(a: crate::UnityEngine::UIElements::FilterParameter, b: crate::UnityEngine::UIElements::FilterParameter) -> bool;
            static fn op_Inequality(a: crate::UnityEngine::UIElements::FilterParameter, b: crate::UnityEngine::UIElements::FilterParameter) -> bool;
            inst fn set_colorValue(value: crate::UnityEngine::Color);
            inst fn set_floatValue(value: f32);
            inst fn set_type(value: crate::UnityEngine::UIElements::FilterParameterType);
        }
    }
}
