use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoTransitionToggleSelectableStateController")]
cordl_type! {
    #[il2cpp("", "NoTransitionToggleSelectableStateController", feature = "NoTransitionToggleSelectableStateController")]
    class NoTransitionToggleSelectableStateController: crate::GlobalNamespace::SelectableStateController_1<__il::Gc<crate::HMUI::NoTransitionsToggle>>, marker = UnityObject {
        methods {
            inst fn HandleNoTransitionToggleSelectionStateDidChange(state: crate::HMUI::UISelectionState);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn ResolveSelectionState(state: crate::HMUI::UISelectionState, animated: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
