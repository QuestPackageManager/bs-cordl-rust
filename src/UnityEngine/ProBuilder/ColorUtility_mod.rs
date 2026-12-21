use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ColorUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ColorUtility", feature = "UnityEngine+ProBuilder+ColorUtility")]
    class ColorUtility: __il::Il2CppObject {
        methods {
            static fn CIELabFromRGB(R: f32, G: f32, B: f32, Scale: f32) -> __il::Gc<crate::UnityEngine::ProBuilder::CIELabColor>;
            static fn DeltaE(lhs: __il::Gc<crate::UnityEngine::ProBuilder::CIELabColor>, rhs: __il::Gc<crate::UnityEngine::ProBuilder::CIELabColor>) -> f32;
            static fn GetColor(vec: crate::UnityEngine::Vector3) -> crate::UnityEngine::Color;
            static fn GetColorName(InColor: crate::UnityEngine::Color) -> __il::Gc<__il::Il2CppString>;
            static fn HSVtoRGB_HSVColor0(hsv: __il::Gc<crate::UnityEngine::ProBuilder::HSVColor>) -> crate::UnityEngine::Color = "HSVtoRGB";
            static fn HSVtoRGB_f32_f32_f32_1(h: f32, s: f32, v: f32) -> crate::UnityEngine::Color = "HSVtoRGB";
            static fn RGBToXYZ_Color0(col: crate::UnityEngine::Color) -> __il::Gc<crate::UnityEngine::ProBuilder::XYZColor> = "RGBToXYZ";
            static fn RGBToXYZ_f32_f32_f32_1(r: f32, g: f32, b: f32) -> __il::Gc<crate::UnityEngine::ProBuilder::XYZColor> = "RGBToXYZ";
            static fn RGBtoHSV(color: crate::UnityEngine::Color) -> __il::Gc<crate::UnityEngine::ProBuilder::HSVColor>;
            static fn XYZToCIE_Lab(xyz: __il::Gc<crate::UnityEngine::ProBuilder::XYZColor>) -> __il::Gc<crate::UnityEngine::ProBuilder::CIELabColor>;
            static fn approx(lhs: f32, rhs: f32) -> bool;
        }
    }
}
