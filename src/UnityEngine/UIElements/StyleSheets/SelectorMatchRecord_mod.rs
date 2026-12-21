use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+SelectorMatchRecord")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "SelectorMatchRecord", feature = "UnityEngine+UIElements+StyleSheets+SelectorMatchRecord")]
    struct SelectorMatchRecord {
        fields {
            pub sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>,
            pub styleSheetIndexInStack: i32,
            pub complexSelector: __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>,
        }
        methods {
            static fn Compare(a: crate::UnityEngine::UIElements::StyleSheets::SelectorMatchRecord, b: crate::UnityEngine::UIElements::StyleSheets::SelectorMatchRecord) -> i32;
            inst fn _ctor(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, styleSheetIndexInStack: i32) = ".ctor";
        }
    }
}
