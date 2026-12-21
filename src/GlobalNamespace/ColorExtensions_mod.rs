use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorExtensions")]
cordl_type! {
    #[il2cpp("", "ColorExtensions", feature = "ColorExtensions")]
    class ColorExtensions: __il::Il2CppObject {
        methods {
            static fn ColorWithAlpha(color: crate::UnityEngine::Color, alpha: f32) -> crate::UnityEngine::Color;
            static fn ColorWithB(color: crate::UnityEngine::Color, b: f32) -> crate::UnityEngine::Color;
            static fn ColorWithG(color: crate::UnityEngine::Color, g: f32) -> crate::UnityEngine::Color;
            static fn ColorWithMultipliedAlpha(color: crate::UnityEngine::Color, alphaMultiplier: f32) -> crate::UnityEngine::Color;
            static fn ColorWithR(color: crate::UnityEngine::Color, r: f32) -> crate::UnityEngine::Color;
            static fn ColorWithValue(color: crate::UnityEngine::Color, value: f32) -> crate::UnityEngine::Color;
            static fn FromHtmlStringRGBA(htmlColor: __il::Gc<__il::Il2CppString>, color: __il::ByRefMut<crate::UnityEngine::Color>) -> bool;
            static fn GetColorFromHtmlString(colorHtmlString: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Color;
            static fn IsEqualTo(a: crate::UnityEngine::Color32, b: crate::UnityEngine::Color32) -> bool;
            static fn LerpRGBUnclamped(a: crate::UnityEngine::Color, b: crate::UnityEngine::Color, t: f32) -> crate::UnityEngine::Color;
            static fn MultiplyRGB(c: crate::UnityEngine::Color, m: f32) -> crate::UnityEngine::Color;
            static fn SaturatedColor(color: crate::UnityEngine::Color, saturation: f32) -> crate::UnityEngine::Color;
            static fn _FromHtmlStringRGBA_g__HtmlStringToFloat_0_0(htmlColor: __il::Gc<__il::Il2CppString>) -> f32 = "<FromHtmlStringRGBA>g__HtmlStringToFloat|0_0";
        }
    }
}
