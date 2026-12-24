use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+NoTransitionsButton")]
cordl_type! {
    #[il2cpp("HMUI", "NoTransitionsButton", feature = "HMUI+NoTransitionsButton")]
    class NoTransitionsButton: crate::UnityEngine::UI::Button, marker = UnityObject {
        implements {
            crate::HMUI::IForcedHighlightHandler,
        }
        fields {
            pub selectionStateDidChangeEvent: __il::Gc<crate::System::Action_1<crate::HMUI::NoTransitionsButton_SelectionState>>,
            pub _selectionState: crate::HMUI::NoTransitionsButton_SelectionState,
            pub _forceHighlighted: bool,
        }
        types {
            #[cfg(feature = "HMUI+NoTransitionsButton+SelectionState")]
            pub SelectionState = crate::HMUI::NoTransitionsButton_SelectionState;
        }
        methods {
            virtual(26) fn DoStateTransition(state: crate::UnityEngine::UI::Selectable_SelectionState, instant: bool);
            ctor fn New();
            inst fn SetForcedHighlight(forced: bool);
            inst fn _ctor() = ".ctor";
            inst fn add_selectionStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::NoTransitionsButton_SelectionState>>);
            inst fn get_selectionState() -> crate::HMUI::NoTransitionsButton_SelectionState;
            inst fn remove_selectionStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::NoTransitionsButton_SelectionState>>);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+NoTransitionsButton+SelectionState")]
cordl_type! {
    #[il2cpp("HMUI", "NoTransitionsButton/SelectionState")]
    enum NoTransitionsButton_SelectionState: i32 {
        Disabled = 3i32,
        Highlighted = 1i32,
        Normal = 0i32,
        Pressed = 2i32,
    }
}
