use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+CSSSpec")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "CSSSpec", feature = "UnityEngine+UIElements+StyleSheets+CSSSpec")]
    class CSSSpec: __il::Il2CppObject {
        methods {
            static fn GetSelectorSpecificity_Il2CppArray1(parts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSelectorPart>>) -> i32 = "GetSelectorSpecificity";
            static fn GetSelectorSpecificity_Il2CppString0(selector: __il::Gc<__il::Il2CppString>) -> i32 = "GetSelectorSpecificity";
            static fn ParseSelector(selector: __il::Gc<__il::Il2CppString>, parts: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSelectorPart>>>) -> bool;
        }
    }
}
