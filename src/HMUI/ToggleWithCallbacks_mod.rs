use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ToggleWithCallbacks")]
cordl_type! {
    #[il2cpp("HMUI", "ToggleWithCallbacks", feature = "HMUI+ToggleWithCallbacks")]
    class ToggleWithCallbacks: crate::UnityEngine::UI::Toggle, marker = UnityObject {
        fields {
            pub stateDidChangeEvent: __il::Gc<crate::System::Action_1<crate::HMUI::ToggleWithCallbacks_SelectionState>>,
        }
        types {
            #[cfg(feature = "HMUI+ToggleWithCallbacks+SelectionState")]
            pub SelectionState = crate::HMUI::ToggleWithCallbacks_SelectionState;
        }
        methods {
            virtual(26) fn DoStateTransition(state: crate::UnityEngine::UI::Selectable_SelectionState, instant: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_stateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::ToggleWithCallbacks_SelectionState>>);
            inst fn get_selectionState() -> crate::HMUI::ToggleWithCallbacks_SelectionState;
            inst fn remove_stateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::ToggleWithCallbacks_SelectionState>>);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+ToggleWithCallbacks+SelectionState")]
cordl_type! {
    #[il2cpp("HMUI", "ToggleWithCallbacks/SelectionState")]
    enum ToggleWithCallbacks_SelectionState: i32 {
        Disabled = 4i32,
        Highlighted = 1i32,
        Normal = 0i32,
        Pressed = 2i32,
        Selected = 3i32,
    }
}
