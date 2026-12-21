use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FilterParameterDeclaration")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FilterParameterDeclaration", feature = "UnityEngine+UIElements+FilterParameterDeclaration")]
    struct FilterParameterDeclaration {
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_InterpolationDefaultValue: crate::UnityEngine::UIElements::FilterParameter,
            pub defaultValue: crate::UnityEngine::UIElements::FilterParameter,
        }
        methods {
            inst fn get_interpolationDefaultValue() -> crate::UnityEngine::UIElements::FilterParameter;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn set_interpolationDefaultValue(value: crate::UnityEngine::UIElements::FilterParameter);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
