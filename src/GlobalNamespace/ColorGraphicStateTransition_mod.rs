use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorGraphicStateTransition")]
cordl_type! {
    #[il2cpp("", "ColorGraphicStateTransition", feature = "ColorGraphicStateTransition")]
    class ColorGraphicStateTransition: crate::GlobalNamespace::ColorStateTransition_1<__il::Gc<crate::UnityEngine::UI::Graphic>>, marker = UnityObject {
        fields {
            pub _colorTween: __il::Gc<crate::Tweening::ColorTween>,
        }
        methods {
            ctor fn New();
            virtual(16) fn SetDisabledState();
            virtual(14) fn SetHighlightedState();
            virtual(13) fn SetNormalState();
            virtual(15) fn SetPressedState();
            virtual(18) fn SetSelectedAndHighlightedState();
            virtual(17) fn SetSelectedState();
            inst fn StartTween(endColor: crate::UnityEngine::Color, transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(12) fn StopCurrentTransitionAnimation();
            virtual(9) fn TransitionToDisabledState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(7) fn TransitionToHighlightedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(6) fn TransitionToNormalState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(8) fn TransitionToPressedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(11) fn TransitionToSelectedAndHighlightedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(10) fn TransitionToSelectedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            inst fn _StartTween_b__14_0(color: crate::UnityEngine::Color) = "<StartTween>b__14_0";
            inst fn _StartTween_b__14_1() = "<StartTween>b__14_1";
            inst fn _ctor() = ".ctor";
        }
    }
}
