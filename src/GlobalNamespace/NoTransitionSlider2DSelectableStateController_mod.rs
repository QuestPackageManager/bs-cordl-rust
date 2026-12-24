use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoTransitionSlider2DSelectableStateController")]
cordl_type! {
    #[il2cpp("", "NoTransitionSlider2DSelectableStateController", feature = "NoTransitionSlider2DSelectableStateController")]
    class NoTransitionSlider2DSelectableStateController: crate::GlobalNamespace::SelectableStateController_1<__il::Gc<crate::HMUI::NoTransitionSlider2D>>, marker = UnityObject {
        methods {
            inst fn HandleSelectionStateDidChange(state: crate::HMUI::NoTransitionSlider2D_SelectionState);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn ResolveSelectionState(state: crate::HMUI::NoTransitionSlider2D_SelectionState, animated: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
