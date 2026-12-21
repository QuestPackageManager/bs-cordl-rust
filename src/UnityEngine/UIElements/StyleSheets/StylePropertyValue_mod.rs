use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StylePropertyValue")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StylePropertyValue", feature = "UnityEngine+UIElements+StyleSheets+StylePropertyValue")]
    struct StylePropertyValue {
        fields {
            pub sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>,
            pub handle: crate::UnityEngine::UIElements::StyleValueHandle,
        }
    }
}
