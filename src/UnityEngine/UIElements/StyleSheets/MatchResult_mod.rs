use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+MatchResult")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "MatchResult", feature = "UnityEngine+UIElements+StyleSheets+MatchResult")]
    struct MatchResult {
        fields {
            pub errorCode: crate::UnityEngine::UIElements::StyleSheets::MatchResultErrorCode,
            pub errorValue: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn get_success() -> bool;
        }
    }
}
