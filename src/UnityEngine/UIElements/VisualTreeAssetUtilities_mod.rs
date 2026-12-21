use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeAssetUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeAssetUtilities", feature = "UnityEngine+UIElements+VisualTreeAssetUtilities")]
    class VisualTreeAssetUtilities: __il::Il2CppObject {
        methods {
            static fn EnumerateEnclosingNamespaces(fullTypeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            static fn FindUxmlNamespaceDefinitionForTypeName(vta: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>, asset: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>, fullTypeName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::UIElements::UxmlNamespaceDefinition;
        }
    }
}
