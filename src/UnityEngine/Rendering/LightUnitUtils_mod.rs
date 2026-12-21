use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LightUnitUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LightUnitUtils", feature = "UnityEngine+Rendering+LightUnitUtils")]
    class LightUnitUtils: __il::Il2CppObject {
        consts {
            SphereSolidAngle: f32 = 12.566371f32;
        }
        methods {
            static fn CandelaToEv100(candela: f32) -> f32;
            static fn CandelaToLumen(candela: f32, solidAngle: f32) -> f32;
            static fn CandelaToLux(candela: f32, distance: f32) -> f32;
            static fn ConvertIntensity(light: __il::Gc<crate::UnityEngine::Light>, intensity: f32, fromUnit: crate::UnityEngine::Rendering::LightUnit, toUnit: crate::UnityEngine::Rendering::LightUnit) -> f32;
            static fn ConvertIntensityInternal(intensity: f32, fromUnit: crate::UnityEngine::Rendering::LightUnit, toUnit: crate::UnityEngine::Rendering::LightUnit, lightType: crate::UnityEngine::LightType, area: f32, luxAtDistance: f32, solidAngle: f32) -> f32;
            static fn Ev100ToCandela(ev100: f32) -> f32;
            static fn Ev100ToNits(ev100: f32) -> f32;
            static fn GetAreaFromDiscLight(discRadius: f32) -> f32;
            static fn GetAreaFromRectangleLight_Vector2_1(rectSize: crate::UnityEngine::Vector2) -> f32 = "GetAreaFromRectangleLight";
            static fn GetAreaFromRectangleLight_f32_f32_0(rectSizeX: f32, rectSizeY: f32) -> f32 = "GetAreaFromRectangleLight";
            static fn GetAreaFromTubeLight(tubeLength: f32) -> f32;
            static fn GetNativeLightUnit(lightType: crate::UnityEngine::LightType) -> crate::UnityEngine::Rendering::LightUnit;
            static fn GetSolidAngle(lightType: crate::UnityEngine::LightType, spotReflector: bool, spotAngle: f32, aspectRatio: f32) -> f32;
            static fn GetSolidAngleFromPointLight() -> f32;
            static fn GetSolidAngleFromPyramidLight(spotAngle: f32, aspectRatio: f32) -> f32;
            static fn GetSolidAngleFromSpotLight(spotAngle: f32) -> f32;
            static fn IsLightUnitSupported(lightType: crate::UnityEngine::LightType, lightUnit: crate::UnityEngine::Rendering::LightUnit) -> bool;
            static fn LumenToCandela(lumen: f32, solidAngle: f32) -> f32;
            static fn LumenToNits(lumen: f32, area: f32) -> f32;
            static fn LuxToCandela(lux: f32, distance: f32) -> f32;
            static fn NitsToEv100(nits: f32) -> f32;
            static fn NitsToLumen(nits: f32, area: f32) -> f32;
            static fn get_k_EvToLuminanceFactor() -> f32;
            static fn get_k_LuminanceToEvFactor() -> f32;
        }
    }
}
