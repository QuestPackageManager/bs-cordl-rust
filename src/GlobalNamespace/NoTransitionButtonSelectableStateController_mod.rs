use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoTransitionButtonSelectableStateController")]
cordl_type! {
    #[il2cpp("", "NoTransitionButtonSelectableStateController", feature = "NoTransitionButtonSelectableStateController")]
    class NoTransitionButtonSelectableStateController: crate::GlobalNamespace::SelectableStateController_1<__il::Gc<crate::HMUI::NoTransitionsButton>>, marker = UnityObject {
        methods {
            inst fn HandleNoTransitionButtonSelectionStateDidChange(state: crate::HMUI::NoTransitionsButton_SelectionState);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn ResolveSelectionState(state: crate::HMUI::NoTransitionsButton_SelectionState, animated: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
