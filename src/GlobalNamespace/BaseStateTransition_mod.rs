use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BaseStateTransition")]
cordl_type! {
    #[il2cpp("", "BaseStateTransition", feature = "BaseStateTransition")]
    class BaseStateTransition: crate::UnityEngine::MonoBehaviour, contract = BaseStateTransition_Methods, marker = UnityObject {
        fields {
            pub _selectableStateController: __il::Gc<crate::GlobalNamespace::SelectableStateController>,
            pub _viewState: crate::GlobalNamespace::SelectableStateController_ViewState,
        }
        methods {
            inst fn HandleSelectableStateControllerStateDidChange(state: crate::GlobalNamespace::SelectableStateController_ViewState, animated: bool);
            ctor fn New();
            virtual(5) fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            virtual(16) fn SetDisabledState();
            virtual(14) fn SetHighlightedState();
            virtual(13) fn SetNormalState();
            virtual(15) fn SetPressedState();
            virtual(18) fn SetSelectedAndHighlightedState();
            virtual(17) fn SetSelectedState();
            inst fn SetState(viewState: crate::GlobalNamespace::SelectableStateController_ViewState);
            virtual(12) fn StopCurrentTransitionAnimation();
            virtual(9) fn TransitionToDisabledState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(7) fn TransitionToHighlightedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(6) fn TransitionToNormalState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(8) fn TransitionToPressedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(11) fn TransitionToSelectedAndHighlightedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(10) fn TransitionToSelectedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_transition() -> __il::Gc<crate::GlobalNamespace::BaseTransitionSO>;
            inst fn get_tweeningManager() -> __il::Gc<crate::Tweening::TimeTweeningManager>;
        }
    }
}
