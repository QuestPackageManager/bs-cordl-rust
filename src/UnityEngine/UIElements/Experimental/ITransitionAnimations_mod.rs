use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Experimental+ITransitionAnimations")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Experimental", "ITransitionAnimations", feature = "UnityEngine+UIElements+Experimental+ITransitionAnimations")]
    interface ITransitionAnimations, contract = ITransitionAnimations_Methods {
        methods {
            virtual(0) fn Start(to: crate::UnityEngine::UIElements::Experimental::StyleValues, durationMs: i32) -> __il::Gc<crate::UnityEngine::UIElements::Experimental::ValueAnimation_1<crate::UnityEngine::UIElements::Experimental::StyleValues>>;
        }
    }
}
