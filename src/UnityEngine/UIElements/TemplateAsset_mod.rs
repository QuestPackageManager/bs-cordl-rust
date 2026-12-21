use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TemplateAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TemplateAsset", feature = "UnityEngine+UIElements+TemplateAsset")]
    class TemplateAsset: crate::UnityEngine::UIElements::VisualElementAsset {
        fields {
            pub m_TemplateAlias: __il::Gc<__il::Il2CppString>,
            pub m_AttributeOverrides: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TemplateAsset_AttributeOverride>>,
            pub m_SerializedDataOverride: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TemplateAsset_UxmlSerializedDataOverride>>,
            pub m_SlotUsages: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::VisualTreeAsset_SlotUsageEntry>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TemplateAsset+AttributeOverride")]
            pub AttributeOverride = crate::UnityEngine::UIElements::TemplateAsset_AttributeOverride;
            #[cfg(feature = "UnityEngine+UIElements+TemplateAsset+UxmlSerializedDataOverride")]
            pub UxmlSerializedDataOverride = crate::UnityEngine::UIElements::TemplateAsset_UxmlSerializedDataOverride;
        }
        methods {
            virtual(7) fn Instantiate(cc: crate::UnityEngine::UIElements::CreationContext) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_attributeOverrides() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TemplateAsset_AttributeOverride>>;
            inst fn get_serializedDataOverrides() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TemplateAsset_UxmlSerializedDataOverride>>;
            inst fn get_slotUsages() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::VisualTreeAsset_SlotUsageEntry>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TemplateAsset+AttributeOverride")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TemplateAsset/AttributeOverride", feature = "UnityEngine+UIElements+TemplateAsset+AttributeOverride")]
    struct TemplateAsset_AttributeOverride {
        fields {
            pub m_ElementName: __il::Gc<__il::Il2CppString>,
            pub m_NamesPath: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_AttributeName: __il::Gc<__il::Il2CppString>,
            pub m_Value: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn NamesPathMatchesElementNamesPath(elementNamesPath: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppString>>>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TemplateAsset+UxmlSerializedDataOverride")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TemplateAsset/UxmlSerializedDataOverride", feature = "UnityEngine+UIElements+TemplateAsset+UxmlSerializedDataOverride")]
    struct TemplateAsset_UxmlSerializedDataOverride {
        fields {
            pub m_ElementId: i32,
            pub m_ElementIdsPath: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_SerializedData: __il::Gc<crate::UnityEngine::UIElements::UxmlSerializedData>,
        }
    }
}
