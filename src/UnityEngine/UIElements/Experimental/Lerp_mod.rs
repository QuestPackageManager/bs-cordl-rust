use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Experimental+Lerp")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Experimental", "Lerp", feature = "UnityEngine+UIElements+Experimental+Lerp")]
    class Lerp: __il::Il2CppObject {
        methods {
            static fn Interpolate_Color_Color1(start: crate::UnityEngine::Color, end: crate::UnityEngine::Color, ratio: f32) -> crate::UnityEngine::Color = "Interpolate";
            static fn Interpolate_StyleValues_StyleValues2(start: crate::UnityEngine::UIElements::Experimental::StyleValues, end: crate::UnityEngine::UIElements::Experimental::StyleValues, ratio: f32) -> crate::UnityEngine::UIElements::Experimental::StyleValues = "Interpolate";
            static fn Interpolate_f32_f32_0(start: f32, end: f32, ratio: f32) -> f32 = "Interpolate";
        }
    }
}
