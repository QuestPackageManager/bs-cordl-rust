use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+MatchResultInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "MatchResultInfo", feature = "UnityEngine+UIElements+StyleSheets+MatchResultInfo")]
    struct MatchResultInfo {
        fields {
            pub success: bool,
            pub triggerPseudoMask: crate::UnityEngine::UIElements::PseudoStates,
            pub dependencyPseudoMask: crate::UnityEngine::UIElements::PseudoStates,
        }
        methods {
            inst fn _ctor(success: bool, triggerPseudoMask: crate::UnityEngine::UIElements::PseudoStates, dependencyPseudoMask: crate::UnityEngine::UIElements::PseudoStates) = ".ctor";
        }
    }
}
