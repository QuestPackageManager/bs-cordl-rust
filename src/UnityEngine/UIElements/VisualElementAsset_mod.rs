use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementAsset", feature = "UnityEngine+UIElements+VisualElementAsset")]
    class VisualElementAsset: crate::UnityEngine::UIElements::UxmlAsset {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_RuleIndex: i32,
            pub m_Text: __il::Gc<__il::Il2CppString>,
            pub m_PickingMode: crate::UnityEngine::UIElements::PickingMode,
            pub m_Classes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_StylesheetPaths: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_Stylesheets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheet>>>,
            pub m_SerializedData: __il::Gc<crate::UnityEngine::UIElements::UxmlSerializedData>,
            pub m_SkipClone: bool,
        }
        methods {
            static fn IdsPathMatchesAttributeOverrideIdsPath(idsPath: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, attributeOverrideIdsPath: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, templateId: i32) -> bool;
            virtual(7) fn Instantiate(cc: crate::UnityEngine::UIElements::CreationContext) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_classes() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_hasStylesheetPaths() -> bool;
            inst fn get_hasStylesheets() -> bool;
            inst fn get_ruleIndex() -> i32;
            inst fn get_serializedData() -> __il::Gc<crate::UnityEngine::UIElements::UxmlSerializedData>;
            inst fn get_skipClone() -> bool;
            inst fn get_stylesheetPaths() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_stylesheets() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheet>>>;
        }
    }
}
