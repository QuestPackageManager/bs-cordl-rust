use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoTransitionTextSliderSelectableStateController")]
cordl_type! {
    #[il2cpp("", "NoTransitionTextSliderSelectableStateController", feature = "NoTransitionTextSliderSelectableStateController")]
    class NoTransitionTextSliderSelectableStateController: crate::GlobalNamespace::SelectableStateController_1<__il::Gc<crate::HMUI::NoTransitionTextSlider>>, marker = UnityObject {
        methods {
            inst fn HandleSelectionStateDidChange(state: crate::HMUI::NoTransitionTextSlider_SelectionState);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn ResolveSelectionState(state: crate::HMUI::NoTransitionTextSlider_SelectionState, animated: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
