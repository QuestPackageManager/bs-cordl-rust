use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+NoTransitionCircleSlider")]
cordl_type! {
    #[il2cpp("HMUI", "NoTransitionCircleSlider", feature = "HMUI+NoTransitionCircleSlider")]
    class NoTransitionCircleSlider: crate::HMUI::CircleSlider, marker = UnityObject {
        fields {
            pub selectionStateDidChangeEvent: __il::Gc<crate::System::Action_1<crate::HMUI::NoTransitionCircleSlider_SelectionState>>,
            pub _selectionState: crate::HMUI::NoTransitionCircleSlider_SelectionState,
        }
        types {
            #[cfg(feature = "HMUI+NoTransitionCircleSlider+SelectionState")]
            pub SelectionState = crate::HMUI::NoTransitionCircleSlider_SelectionState;
        }
        methods {
            virtual(26) fn DoStateTransition(state: crate::UnityEngine::UI::Selectable_SelectionState, instant: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_selectionStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::NoTransitionCircleSlider_SelectionState>>);
            inst fn get_selectionState() -> crate::HMUI::NoTransitionCircleSlider_SelectionState;
            inst fn remove_selectionStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::NoTransitionCircleSlider_SelectionState>>);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+NoTransitionCircleSlider+SelectionState")]
cordl_type! {
    #[il2cpp("HMUI", "NoTransitionCircleSlider/SelectionState")]
    enum NoTransitionCircleSlider_SelectionState: i32 {
        Disabled = 3i32,
        Highlighted = 1i32,
        Normal = 0i32,
        Pressed = 2i32,
    }
}
