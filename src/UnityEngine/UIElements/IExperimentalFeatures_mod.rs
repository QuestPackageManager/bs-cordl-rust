use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IExperimentalFeatures")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IExperimentalFeatures", feature = "UnityEngine+UIElements+IExperimentalFeatures")]
    interface IExperimentalFeatures, contract = IExperimentalFeatures_Methods {
        methods {
            virtual(0) fn get_animation() -> __il::Gc<crate::UnityEngine::UIElements::Experimental::ITransitionAnimations>;
        }
    }
}
