use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+NoTransitionSlider2D")]
cordl_type! {
    #[il2cpp("HMUI", "NoTransitionSlider2D", feature = "HMUI+NoTransitionSlider2D")]
    class NoTransitionSlider2D: crate::HMUI::Slider2D, marker = UnityObject {
        fields {
            pub selectionStateDidChangeEvent: __il::Gc<crate::System::Action_1<crate::HMUI::NoTransitionSlider2D_SelectionState>>,
            pub _selectionState: crate::HMUI::NoTransitionSlider2D_SelectionState,
        }
        types {
            #[cfg(feature = "HMUI+NoTransitionSlider2D+SelectionState")]
            pub SelectionState = crate::HMUI::NoTransitionSlider2D_SelectionState;
        }
        methods {
            virtual(26) fn DoStateTransition(state: crate::UnityEngine::UI::Selectable_SelectionState, instant: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_selectionStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::NoTransitionSlider2D_SelectionState>>);
            inst fn get_selectionState() -> crate::HMUI::NoTransitionSlider2D_SelectionState;
            inst fn remove_selectionStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::NoTransitionSlider2D_SelectionState>>);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+NoTransitionSlider2D+SelectionState")]
cordl_type! {
    #[il2cpp("HMUI", "NoTransitionSlider2D/SelectionState")]
    enum NoTransitionSlider2D_SelectionState: i32 {
        Disabled = 3i32,
        Highlighted = 1i32,
        Normal = 0i32,
        Pressed = 2i32,
    }
}
