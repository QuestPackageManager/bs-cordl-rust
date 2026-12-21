use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlObjectAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlObjectAsset", feature = "UnityEngine+UIElements+UxmlObjectAsset")]
    class UxmlObjectAsset: crate::UnityEngine::UIElements::UxmlAsset {
        fields {
            pub m_IsField: bool,
        }
        methods {
            ctor fn New(fullTypeNameOrFieldName: __il::Gc<__il::Il2CppString>, isField: bool, xmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(fullTypeNameOrFieldName: __il::Gc<__il::Il2CppString>, isField: bool, xmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition) = ".ctor";
            inst fn get_isField() -> bool;
        }
    }
}
