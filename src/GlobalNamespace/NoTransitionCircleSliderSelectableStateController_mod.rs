use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoTransitionCircleSliderSelectableStateController")]
cordl_type! {
    #[il2cpp("", "NoTransitionCircleSliderSelectableStateController", feature = "NoTransitionCircleSliderSelectableStateController")]
    class NoTransitionCircleSliderSelectableStateController: crate::GlobalNamespace::SelectableStateController_1<__il::Gc<crate::HMUI::NoTransitionCircleSlider>>, marker = UnityObject {
        methods {
            inst fn HandleSelectionStateDidChange(state: crate::HMUI::NoTransitionCircleSlider_SelectionState);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn ResolveSelectionState(state: crate::HMUI::NoTransitionCircleSlider_SelectionState, animated: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
