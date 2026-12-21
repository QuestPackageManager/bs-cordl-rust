use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlAsset", feature = "UnityEngine+UIElements+UxmlAsset")]
    class UxmlAsset: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::IUxmlAttributes,
        }
        fields {
            pub m_FullTypeName: __il::Gc<__il::Il2CppString>,
            pub m_XmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition,
            pub m_Id: i32,
            pub m_OrderInDocument: i32,
            pub m_ParentId: i32,
            pub m_NamespaceDefinitions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UxmlNamespaceDefinition>>,
            pub m_Properties: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            NullNodeType: &'static str = "null";
        }
        methods {
            ctor fn New(fullTypeName: __il::Gc<__il::Il2CppString>, xmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition);
            inst fn RemoveAttribute(attributeName: __il::Gc<__il::Il2CppString>);
            inst fn SetAttribute(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn SetOrAddProperty(propertyName: __il::Gc<__il::Il2CppString>, propertyValue: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetAttributeValue(propertyName: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn _ctor(fullTypeName: __il::Gc<__il::Il2CppString>, xmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition) = ".ctor";
            inst fn get_fullTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_id() -> i32;
            inst fn get_orderInDocument() -> i32;
            inst fn get_parentId() -> i32;
            inst fn set_id(value: i32);
            inst fn set_parentId(value: i32);
        }
    }
}
