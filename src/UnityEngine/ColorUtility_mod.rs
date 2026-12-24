use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ColorUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "ColorUtility", feature = "UnityEngine+ColorUtility")]
    class ColorUtility: __il::Il2CppObject {
        methods {
            static fn DoTryParseHtmlColor(htmlString: __il::Gc<__il::Il2CppString>, color: __il::ByRefMut<crate::UnityEngine::Color32>) -> bool;
            static fn DoTryParseHtmlColor_Injected(htmlString: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, color: __il::ByRefMut<crate::UnityEngine::Color32>) -> bool;
            static fn HexDigitValue(c: __il::Il2CppChar) -> i32;
            static fn IsHexString(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool;
            static fn ToHtmlStringRGB_ByRef1(color: __il::ByRef<crate::UnityEngine::Color>) -> __il::Gc<__il::Il2CppString> = "ToHtmlStringRGB";
            static fn ToHtmlStringRGB_Color0(color: crate::UnityEngine::Color) -> __il::Gc<__il::Il2CppString> = "ToHtmlStringRGB";
            static fn TryHexToByte(span: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, result: __il::ByRefMut<u8>) -> bool;
            static fn TryParseHexColor(hex: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, color: __il::ByRefMut<crate::UnityEngine::Color>) -> bool;
            static fn TryParseHtmlString_Il2CppString0(htmlString: __il::Gc<__il::Il2CppString>, color: __il::ByRefMut<crate::UnityEngine::Color>) -> bool = "TryParseHtmlString";
            static fn TryParseHtmlString_ReadOnlySpan_1_1(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, color: __il::ByRefMut<crate::UnityEngine::Color>) -> bool = "TryParseHtmlString";
            static fn get_HtmlColorNames() -> crate::System::ReadOnlySpan_1<__il::Gc<__il::Il2CppString>>;
            static fn get_HtmlColorValues() -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Color32>;
        }
    }
}
