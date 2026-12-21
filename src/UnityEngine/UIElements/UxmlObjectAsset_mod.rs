use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlObjectAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlObjectAsset", feature = "UnityEngine+UIElements+UxmlObjectAsset")]
    class UxmlObjectAsset: crate::UnityEngine::UIElements::UxmlAsset {
        fields {
            pub m_ParentId: i32,
            pub m_IsField: bool,
        }
        methods {
            virtual(7) fn Accepts(asset: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>, errorMessage: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            virtual(6) fn HasParent() -> bool;
            ctor fn New(fullTypeNameOrFieldName: __il::Gc<__il::Il2CppString>, isField: bool, xmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(fullTypeNameOrFieldName: __il::Gc<__il::Il2CppString>, isField: bool, xmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition) = ".ctor";
            inst fn get_isField() -> bool;
            inst fn get_parentId() -> i32;
            inst fn set_parentId(value: i32);
        }
    }
}
