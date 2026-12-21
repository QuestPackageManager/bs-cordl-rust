use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SelectorUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SelectorUtility", feature = "UnityEngine+UIElements+SelectorUtility")]
    class SelectorUtility: __il::Il2CppObject {
        methods {
            static fn ExtractSelectorsAndSpecificityFromString(complexSelectorStr: __il::Gc<__il::Il2CppString>, selectors: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleSelector>>>>, specificity: __il::ByRefMut<i32>, error: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
        }
    }
}
