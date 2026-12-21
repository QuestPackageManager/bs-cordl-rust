use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlNamespaceDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlNamespaceDefinition", feature = "UnityEngine+UIElements+UxmlNamespaceDefinition")]
    struct UxmlNamespaceDefinition {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::UxmlNamespaceDefinition>,
        }
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub resolvedNamespace: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_UxmlNamespaceDefinition0(other: crate::UnityEngine::UIElements::UxmlNamespaceDefinition) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn get_Empty() -> crate::UnityEngine::UIElements::UxmlNamespaceDefinition;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::UxmlNamespaceDefinition, rhs: crate::UnityEngine::UIElements::UxmlNamespaceDefinition) -> bool;
        }
    }
}
