use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StyleSheetExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StyleSheetExtensions", feature = "UnityEngine+UIElements+StyleSheets+StyleSheetExtensions")]
    class StyleSheetExtensions: __il::Il2CppObject {
        methods {
            static fn IsVarFunction(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> bool;
            static fn ReadAsString(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
