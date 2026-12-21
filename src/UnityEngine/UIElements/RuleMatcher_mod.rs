use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RuleMatcher")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RuleMatcher", feature = "UnityEngine+UIElements+RuleMatcher")]
    struct RuleMatcher {
        fields {
            pub sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>,
            pub complexSelector: __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
