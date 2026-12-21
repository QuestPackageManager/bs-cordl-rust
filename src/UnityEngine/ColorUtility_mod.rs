use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ColorUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "ColorUtility", feature = "UnityEngine+ColorUtility")]
    class ColorUtility: __il::Il2CppObject {
        methods {
            static fn DoTryParseHtmlColor(htmlString: __il::Gc<__il::Il2CppString>, color: __il::ByRefMut<crate::UnityEngine::Color32>) -> bool;
            static fn DoTryParseHtmlColor_Injected(htmlString: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, color: __il::ByRefMut<crate::UnityEngine::Color32>) -> bool;
            static fn ToHtmlStringRGB(color: crate::UnityEngine::Color) -> __il::Gc<__il::Il2CppString>;
            static fn TryParseHtmlString(htmlString: __il::Gc<__il::Il2CppString>, color: __il::ByRefMut<crate::UnityEngine::Color>) -> bool;
        }
    }
}
