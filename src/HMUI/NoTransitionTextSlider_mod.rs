use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+NoTransitionTextSlider")]
cordl_type! {
    #[il2cpp("HMUI", "NoTransitionTextSlider", feature = "HMUI+NoTransitionTextSlider")]
    class NoTransitionTextSlider: crate::HMUI::TextSlider, marker = UnityObject {
        fields {
            pub selectionStateDidChangeEvent: __il::Gc<crate::System::Action_1<crate::HMUI::NoTransitionTextSlider_SelectionState>>,
            pub _selectionState: crate::HMUI::NoTransitionTextSlider_SelectionState,
        }
        types {
            #[cfg(feature = "HMUI+NoTransitionTextSlider+SelectionState")]
            pub SelectionState = crate::HMUI::NoTransitionTextSlider_SelectionState;
        }
        methods {
            virtual(26) fn DoStateTransition(state: crate::UnityEngine::UI::Selectable_SelectionState, instant: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_selectionStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::NoTransitionTextSlider_SelectionState>>);
            inst fn get_selectionState() -> crate::HMUI::NoTransitionTextSlider_SelectionState;
            inst fn remove_selectionStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::NoTransitionTextSlider_SelectionState>>);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+NoTransitionTextSlider+SelectionState")]
cordl_type! {
    #[il2cpp("HMUI", "NoTransitionTextSlider/SelectionState")]
    enum NoTransitionTextSlider_SelectionState: i32 {
        Disabled = 3i32,
        Highlighted = 1i32,
        Normal = 0i32,
        Pressed = 2i32,
    }
}
