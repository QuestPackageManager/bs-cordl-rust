use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ColorUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ColorUtils", feature = "UnityEngine+Rendering+ColorUtils")]
    class ColorUtils: __il::Il2CppObject {
        methods {
            static fn CIExyToLMS(x: f32, y: f32) -> crate::UnityEngine::Vector3;
            static fn ColorBalanceToLMSCoeffs(temperature: f32, tint: f32) -> crate::UnityEngine::Vector3;
            static fn ComputeEV100(aperture: f32, shutterSpeed: f32, ISO: f32) -> f32;
            static fn ComputeEV100FromAvgLuminance(avgLuminance: f32) -> f32;
            static fn ComputeISO(aperture: f32, shutterSpeed: f32, targetEV100: f32) -> f32;
            static fn ConvertEV100ToExposure(EV100: f32) -> f32;
            static fn ConvertExposureToEV100(exposure: f32) -> f32;
            static fn Luminance(color: __il::ByRef<crate::UnityEngine::Color>) -> f32;
            static fn PrepareLiftGammaGain(inLift: __il::ByRef<crate::UnityEngine::Vector4>, inGamma: __il::ByRef<crate::UnityEngine::Vector4>, inGain: __il::ByRef<crate::UnityEngine::Vector4>) -> crate::System::ValueTuple_3<crate::UnityEngine::Vector4, crate::UnityEngine::Vector4, crate::UnityEngine::Vector4>;
            static fn PrepareShadowsMidtonesHighlights(inShadows: __il::ByRef<crate::UnityEngine::Vector4>, inMidtones: __il::ByRef<crate::UnityEngine::Vector4>, inHighlights: __il::ByRef<crate::UnityEngine::Vector4>) -> crate::System::ValueTuple_3<crate::UnityEngine::Vector4, crate::UnityEngine::Vector4, crate::UnityEngine::Vector4>;
            static fn PrepareSplitToning(inShadows: __il::ByRef<crate::UnityEngine::Vector4>, inHighlights: __il::ByRef<crate::UnityEngine::Vector4>, balance: f32) -> crate::System::ValueTuple_2<crate::UnityEngine::Vector4, crate::UnityEngine::Vector4>;
            static fn StandardIlluminantY(x: f32) -> f32;
            static fn ToHex(c: crate::UnityEngine::Color) -> u32;
            static fn ToRGBA(hex: u32) -> crate::UnityEngine::Color;
            static fn get_lensImperfectionExposureScale() -> f32;
        }
    }
}
