use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementAsset", feature = "UnityEngine+UIElements+VisualElementAsset")]
    class VisualElementAsset: crate::UnityEngine::UIElements::UxmlAsset {
        fields {
            pub m_RuleIndex: i32,
            pub m_Classes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_StylesheetPaths: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_Stylesheets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheet>>>,
            pub m_SerializedData: __il::Gc<crate::UnityEngine::UIElements::UxmlSerializedData>,
            pub m_SkipClone: bool,
        }
        consts {
            k_LostInlineStyles: &'static str = "VisualElementAsset previously had inline styles that were lost.";
        }
        methods {
            virtual(7) fn Accepts(asset: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>, errorMessage: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn IdsPathMatchesAttributeOverrideIdsPath(idsPath: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, attributeOverrideIdsPath: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, templateId: i32) -> bool;
            virtual(8) fn Instantiate(cc: crate::UnityEngine::UIElements::CreationContext) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            ctor fn New(fullTypeName: __il::Gc<__il::Il2CppString>, xmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition);
            virtual(5) fn OnVisualTreeAssetChanged(previousVta: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>, newVta: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(fullTypeName: __il::Gc<__il::Il2CppString>, xmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition) = ".ctor";
            inst fn get_classes() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_hasStylesheetPaths() -> bool;
            inst fn get_hasStylesheets() -> bool;
            inst fn get_ruleIndex() -> i32;
            inst fn get_serializedData() -> __il::Gc<crate::UnityEngine::UIElements::UxmlSerializedData>;
            inst fn get_skipClone() -> bool;
            inst fn get_stylesheetPaths() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_stylesheets() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheet>>>;
            inst fn set_ruleIndex(value: i32);
        }
    }
}
