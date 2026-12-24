use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+Interactable")]
cordl_type! {
    #[il2cpp("HMUI", "Interactable", feature = "HMUI+Interactable")]
    class Interactable: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        fields {
            pub _interactable: bool,
            pub interactableChangeEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::Interactable>, bool>>,
            pub _groupsAllowInteraction: bool,
            pub _canvasGroupCache: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::CanvasGroup>>>,
        }
        methods {
            ctor fn New();
            virtual(14) fn OnCanvasGroupChanged();
            inst fn ParentGroupAllowsInteraction() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn add_interactableChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::Interactable>, bool>>);
            inst fn get_interactable() -> bool;
            inst fn remove_interactableChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::Interactable>, bool>>);
            inst fn set_interactable(value: bool);
        }
    }
}
