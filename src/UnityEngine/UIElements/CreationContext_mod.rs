use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CreationContext")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CreationContext", feature = "UnityEngine+UIElements+CreationContext")]
    struct CreationContext {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::CreationContext>,
        }
        fields {
            pub _target_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _veaIdsPath_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub _templateAsset_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::TemplateAsset>,
            pub _visualTreeAsset_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
            pub _slotInsertionPoints_k__BackingField: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub _attributeOverrides_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::CreationContext_AttributeOverrideRange>>,
            pub _serializedDataOverrides_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::CreationContext_SerializedDataOverrideRange>>,
            pub _namesPath_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+CreationContext+AttributeOverrideRange")]
            pub AttributeOverrideRange = crate::UnityEngine::UIElements::CreationContext_AttributeOverrideRange;
            #[cfg(feature = "UnityEngine+UIElements+CreationContext+SerializedDataOverrideRange")]
            pub SerializedDataOverrideRange = crate::UnityEngine::UIElements::CreationContext_SerializedDataOverrideRange;
        }
        methods {
            inst fn Equals_CreationContext1(other: crate::UnityEngine::UIElements::CreationContext) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor_Dictionary_2_List_1_1(slotInsertionPoints: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, attributeOverrides: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::CreationContext_AttributeOverrideRange>>) = ".ctor";
            inst fn _ctor_Dictionary_2_List_1_List_1_VisualTreeAsset_VisualElement_List_1_List_1_TemplateAsset4(slotInsertionPoints: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, attributeOverrides: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::CreationContext_AttributeOverrideRange>>, serializedDataOverrides: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::CreationContext_SerializedDataOverrideRange>>, vta: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>, target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, veaIdsPath: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, namesPath: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, ta: __il::Gc<crate::UnityEngine::UIElements::TemplateAsset>) = ".ctor";
            inst fn _ctor_Dictionary_2_List_1_VisualTreeAsset_VisualElement3(slotInsertionPoints: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, attributeOverrides: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::CreationContext_AttributeOverrideRange>>, vta: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>, target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = ".ctor";
            inst fn _ctor_Dictionary_2_VisualTreeAsset_VisualElement2(slotInsertionPoints: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, vta: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>, target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = ".ctor";
            inst fn _ctor_VisualTreeAsset0(vta: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>) = ".ctor";
            inst fn get_attributeOverrides() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::CreationContext_AttributeOverrideRange>>;
            inst fn get_hasOverrides() -> bool;
            inst fn get_namesPath() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_serializedDataOverrides() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::CreationContext_SerializedDataOverrideRange>>;
            inst fn get_slotInsertionPoints() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_target() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_templateAsset() -> __il::Gc<crate::UnityEngine::UIElements::TemplateAsset>;
            inst fn get_veaIdsPath() -> __il::Gc<crate::System::Collections::Generic::List_1<i32>>;
            inst fn get_visualTreeAsset() -> __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>;
            inst fn set_attributeOverrides(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::CreationContext_AttributeOverrideRange>>);
            inst fn set_namesPath(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn set_serializedDataOverrides(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::CreationContext_SerializedDataOverrideRange>>);
            inst fn set_slotInsertionPoints(value: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn set_target(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_templateAsset(value: __il::Gc<crate::UnityEngine::UIElements::TemplateAsset>);
            inst fn set_veaIdsPath(value: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn set_visualTreeAsset(value: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CreationContext+AttributeOverrideRange")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CreationContext/AttributeOverrideRange", feature = "UnityEngine+UIElements+CreationContext+AttributeOverrideRange")]
    struct CreationContext_AttributeOverrideRange {
        fields {
            pub sourceAsset: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
            pub attributeOverrides: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TemplateAsset_AttributeOverride>>,
        }
        methods {
            inst fn _ctor(sourceAsset: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>, attributeOverrides: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TemplateAsset_AttributeOverride>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CreationContext+SerializedDataOverrideRange")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CreationContext/SerializedDataOverrideRange", feature = "UnityEngine+UIElements+CreationContext+SerializedDataOverrideRange")]
    struct CreationContext_SerializedDataOverrideRange {
        fields {
            pub sourceAsset: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
            pub templateId: i32,
            pub attributeOverrides: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TemplateAsset_UxmlSerializedDataOverride>>,
        }
    }
}
