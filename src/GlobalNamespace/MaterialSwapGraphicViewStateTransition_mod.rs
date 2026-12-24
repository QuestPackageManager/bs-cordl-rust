use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialSwapGraphicViewStateTransition")]
cordl_type! {
    #[il2cpp("", "MaterialSwapGraphicViewStateTransition", feature = "MaterialSwapGraphicViewStateTransition")]
    class MaterialSwapGraphicViewStateTransition: crate::GlobalNamespace::BaseStateTransition_1<__il::Gc<crate::UnityEngine::UI::Graphic>>, marker = UnityObject {
        fields {
            pub _transition: __il::Gc<crate::GlobalNamespace::MaterialSwapTransitionSO>,
        }
        methods {
            ctor fn New();
            virtual(16) fn SetDisabledState();
            virtual(14) fn SetHighlightedState();
            virtual(13) fn SetNormalState();
            virtual(15) fn SetPressedState();
            virtual(18) fn SetSelectedAndHighlightedState();
            virtual(17) fn SetSelectedState();
            virtual(9) fn TransitionToDisabledState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(7) fn TransitionToHighlightedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(6) fn TransitionToNormalState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(8) fn TransitionToPressedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(11) fn TransitionToSelectedAndHighlightedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            virtual(10) fn TransitionToSelectedState(transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_transition() -> __il::Gc<crate::GlobalNamespace::BaseTransitionSO>;
        }
    }
}
