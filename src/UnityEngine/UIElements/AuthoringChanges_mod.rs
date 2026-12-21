use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+AuthoringChanges")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "AuthoringChanges", feature = "UnityEngine+UIElements+AuthoringChanges")]
    class AuthoringChanges: __il::Il2CppObject {
        fields {
            pub _addedOrMovedElements_k__BackingField: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub _removedFromPanel_k__BackingField: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub _styleChanged_k__BackingField: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub _stylingContextChanged_k__BackingField: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub _bindingContextChanged_k__BackingField: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
        }
        methods {
            inst fn Clear();
            inst fn ContainsChanges() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_addedOrMovedElements() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_bindingContextChanged() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_removedFromPanel() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_styleChanged() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_stylingContextChanged() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
        }
    }
}
