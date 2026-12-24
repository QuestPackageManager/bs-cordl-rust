use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PositionRectTransformViewStateTransition")]
cordl_type! {
    #[il2cpp("", "PositionRectTransformViewStateTransition", feature = "PositionRectTransformViewStateTransition")]
    class PositionRectTransformViewStateTransition: crate::GlobalNamespace::BaseStateTransition_1<__il::Gc<crate::UnityEngine::RectTransform>>, marker = UnityObject {
        fields {
            pub _transition: __il::Gc<crate::GlobalNamespace::Vector3TransitionSO>,
            pub _vectorTween: __il::Gc<crate::Tweening::Vector3Tween>,
        }
        methods {
            ctor fn New();
            virtual(16) fn SetDisabledState();
            virtual(14) fn SetHighlightedState();
            virtual(13) fn SetNormalState();
            virtual(15) fn SetPressedState();
            virtual(18) fn SetSelectedAndHighlightedState();
            virtual(17) fn SetSelectedState();
            inst fn StartTween(endPosition: crate::UnityEngine::Vector3, transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(12) fn StopCurrentTransitionAnimation();
            virtual(9) fn TransitionToDisabledState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(7) fn TransitionToHighlightedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(6) fn TransitionToNormalState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(8) fn TransitionToPressedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(11) fn TransitionToSelectedAndHighlightedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(10) fn TransitionToSelectedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            inst fn _StartTween_b__17_0(pos: crate::UnityEngine::Vector3) = "<StartTween>b__17_0";
            inst fn _StartTween_b__17_1() = "<StartTween>b__17_1";
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_transition() -> __il::Gc<crate::GlobalNamespace::BaseTransitionSO>;
        }
    }
}
