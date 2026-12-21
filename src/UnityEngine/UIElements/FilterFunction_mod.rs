use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FilterFunction")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FilterFunction", feature = "UnityEngine+UIElements+FilterFunction")]
    struct FilterFunction {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::FilterFunction>,
        }
        fields {
            pub m_Type: crate::UnityEngine::UIElements::FilterFunctionType,
            pub m_Parameters: crate::UnityEngine::UIElements::Layout::FixedBuffer4_1<crate::UnityEngine::UIElements::FilterParameter>,
            pub m_ParameterCount: i32,
            pub m_CustomDefinition: __il::Gc<crate::UnityEngine::UIElements::FilterFunctionDefinition>,
        }
        methods {
            inst fn AddParameter(p: crate::UnityEngine::UIElements::FilterParameter);
            inst fn ClearParameters();
            inst fn Equals_FilterFunction0(other: crate::UnityEngine::UIElements::FilterFunction) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn GetDefinition() -> __il::Gc<crate::UnityEngine::UIElements::FilterFunctionDefinition>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_FilterFunctionDefinition1(customDefinition: __il::Gc<crate::UnityEngine::UIElements::FilterFunctionDefinition>, parameters: crate::UnityEngine::UIElements::Layout::FixedBuffer4_1<crate::UnityEngine::UIElements::FilterParameter>, paramCount: i32) = ".ctor";
            inst fn _ctor_FilterFunctionType0(_cordl_type: crate::UnityEngine::UIElements::FilterFunctionType, parameters: crate::UnityEngine::UIElements::Layout::FixedBuffer4_1<crate::UnityEngine::UIElements::FilterParameter>, paramCount: i32) = ".ctor";
            inst fn get_customDefinition() -> __il::Gc<crate::UnityEngine::UIElements::FilterFunctionDefinition>;
            inst fn get_parameterCount() -> i32;
            inst fn get_parameters() -> crate::UnityEngine::UIElements::Layout::FixedBuffer4_1<crate::UnityEngine::UIElements::FilterParameter>;
            inst fn get_type() -> crate::UnityEngine::UIElements::FilterFunctionType;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::FilterFunction, rhs: crate::UnityEngine::UIElements::FilterFunction) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::FilterFunction, rhs: crate::UnityEngine::UIElements::FilterFunction) -> bool;
            inst fn set_customDefinition(value: __il::Gc<crate::UnityEngine::UIElements::FilterFunctionDefinition>);
            inst fn set_type(value: crate::UnityEngine::UIElements::FilterFunctionType);
        }
    }
}
