use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GradientImageViewStateTransition")]
cordl_type! {
    #[il2cpp("", "GradientImageViewStateTransition", feature = "GradientImageViewStateTransition")]
    class GradientImageViewStateTransition: crate::GlobalNamespace::BaseStateTransition_1<__il::Gc<crate::HMUI::ImageView>>, marker = UnityObject {
        fields {
            pub _transition: __il::Gc<crate::GlobalNamespace::GradientTransitionSO>,
            pub _colorTweenA: __il::Gc<crate::Tweening::ColorTween>,
            pub _colorTweenB: __il::Gc<crate::Tweening::ColorTween>,
        }
        methods {
            ctor fn New();
            inst fn SetColors(startColor: crate::UnityEngine::Color, endColor: crate::UnityEngine::Color);
            virtual(16) fn SetDisabledState();
            virtual(14) fn SetHighlightedState();
            virtual(13) fn SetNormalState();
            virtual(15) fn SetPressedState();
            virtual(18) fn SetSelectedAndHighlightedState();
            virtual(17) fn SetSelectedState();
            inst fn StartTween(startColor: crate::UnityEngine::Color, endColor: crate::UnityEngine::Color, tweenAction: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>, onCompleteAction: __il::Gc<crate::System::Action>, transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>, colorTween: __il::ByRefMut<__il::Gc<crate::Tweening::ColorTween>>);
            inst fn StartTweens(endColor1: crate::UnityEngine::Color, endColor2: crate::UnityEngine::Color, transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(12) fn StopCurrentTransitionAnimation();
            virtual(9) fn TransitionToDisabledState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(7) fn TransitionToHighlightedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(6) fn TransitionToNormalState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(8) fn TransitionToPressedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(11) fn TransitionToSelectedAndHighlightedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(10) fn TransitionToSelectedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            inst fn _StartTweens_b__18_2(color: crate::UnityEngine::Color) = "<StartTweens>b__18_2";
            inst fn _StartTweens_b__18_3(color: crate::UnityEngine::Color) = "<StartTweens>b__18_3";
            inst fn _StartTweens_g__Color1CompleteAction_18_0() = "<StartTweens>g__Color1CompleteAction|18_0";
            inst fn _StartTweens_g__Color2CompleteAction_18_1() = "<StartTweens>g__Color2CompleteAction|18_1";
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_transition() -> __il::Gc<crate::GlobalNamespace::BaseTransitionSO>;
        }
    }
}
