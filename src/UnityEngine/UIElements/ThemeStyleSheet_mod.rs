use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ThemeStyleSheet")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ThemeStyleSheet", feature = "UnityEngine+UIElements+ThemeStyleSheet")]
    class ThemeStyleSheet: crate::UnityEngine::UIElements::StyleSheet, marker = UnityObject {
        methods {
            ctor fn New();
            virtual(4) fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
