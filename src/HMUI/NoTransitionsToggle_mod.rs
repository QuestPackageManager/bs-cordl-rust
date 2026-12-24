use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+NoTransitionsToggle")]
cordl_type! {
    #[il2cpp("HMUI", "NoTransitionsToggle", feature = "HMUI+NoTransitionsToggle")]
    class NoTransitionsToggle: crate::UnityEngine::UI::Toggle, marker = UnityObject {
        fields {
            pub selectionStateDidChangeEvent: __il::Gc<crate::System::Action_1<crate::HMUI::UISelectionState>>,
            pub _selectionState: crate::HMUI::UISelectionState,
        }
        methods {
            virtual(4) fn Awake();
            virtual(26) fn DoStateTransition(state: crate::UnityEngine::UI::Selectable_SelectionState, instant: bool);
            ctor fn New();
            inst fn SetSelectionState(state: crate::HMUI::UISelectionState);
            inst fn _Awake_b__6_0(_cordl__: bool) = "<Awake>b__6_0";
            inst fn _ctor() = ".ctor";
            inst fn add_selectionStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::UISelectionState>>);
            inst fn get_selectionState() -> crate::HMUI::UISelectionState;
            inst fn remove_selectionStateDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::HMUI::UISelectionState>>);
        }
    }
}
