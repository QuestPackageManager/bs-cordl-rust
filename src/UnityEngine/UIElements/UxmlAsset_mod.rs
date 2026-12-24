use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlAsset", feature = "UnityEngine+UIElements+UxmlAsset")]
    class UxmlAsset: __il::Il2CppObject, contract = UxmlAsset_Methods {
        implements {
            crate::UnityEngine::UIElements::IUxmlAttributes,
        }
        fields {
            pub m_FullTypeName: __il::Gc<__il::Il2CppString>,
            pub m_XmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition,
            pub m_Id: i32,
            pub m_Parent: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>,
            pub m_Children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UxmlAsset>>>,
            pub m_VisualTreeAsset: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
            pub m_NamespaceDefinitions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UxmlNamespaceDefinition>>,
            pub m_Properties: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UxmlProperty>>,
        }
        consts {
            NullNodeType: &'static str = "null";
        }
        methods {
            abstract(7) fn Accepts(asset: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>, errorMessage: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn Add(asset: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>);
            inst fn GetChildrenUxmlObjectAssets(children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UxmlObjectAsset>>>);
            inst fn GetField(fieldName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::UxmlObjectAsset>;
            virtual(6) fn HasParent() -> bool;
            inst fn IndexOf(asset: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>) -> i32;
            inst fn Insert(index: i32, asset: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>);
            inst fn InsertInChildren(index: i32, asset: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>);
            inst fn IsAncestorOf(other: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>) -> bool;
            ctor fn New(fullTypeName: __il::Gc<__il::Il2CppString>, xmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition);
            virtual(5) fn OnVisualTreeAssetChanged(previousVta: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>, newVta: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
            inst fn RemoveAttribute(attributeName: __il::Gc<__il::Il2CppString>);
            inst fn RemoveFromChildren_UxmlAsset0(child: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>) = "RemoveFromChildren";
            inst fn RemoveFromChildren_i32_1(index: i32) = "RemoveFromChildren";
            inst fn SetAttribute(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn SetOrAddProperty(propertyName: __il::Gc<__il::Il2CppString>, propertyValue: __il::Gc<__il::Il2CppString>);
            inst fn SetParent(parent: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>);
            inst fn SetVisualTreeAsset(vta: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
            inst fn SetVisualTreeAssetWithOutNotify(vta: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetAttributeValue(propertyName: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn _ctor(fullTypeName: __il::Gc<__il::Il2CppString>, xmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition) = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>;
            inst fn get_childCount() -> i32;
            inst fn get_fullTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_id() -> i32;
            inst fn get_isRoot() -> bool;
            inst fn get_namespaceDefinitions() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UxmlNamespaceDefinition>>;
            inst fn get_parentAsset() -> __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>;
            inst fn get_visualTreeAsset() -> __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>;
            inst fn set_id(value: i32);
        }
    }
}
