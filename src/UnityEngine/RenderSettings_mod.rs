use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RenderSettings")]
cordl_type! {
    #[il2cpp("UnityEngine", "RenderSettings", feature = "UnityEngine+RenderSettings")]
    class RenderSettings: crate::UnityEngine::Object {
        methods {
            static fn GetRenderSettings() -> __il::Gc<crate::UnityEngine::Object>;
            static fn GetRenderSettings_Injected() -> crate::System::IntPtr;
            ctor fn New();
            static fn Reset();
            inst fn _ctor() = ".ctor";
            static fn get_ambientEquatorColor() -> crate::UnityEngine::Color;
            static fn get_ambientEquatorColor_Injected(ret: __il::ByRefMut<crate::UnityEngine::Color>);
            static fn get_ambientGroundColor() -> crate::UnityEngine::Color;
            static fn get_ambientGroundColor_Injected(ret: __il::ByRefMut<crate::UnityEngine::Color>);
            static fn get_ambientIntensity() -> f32;
            static fn get_ambientLight() -> crate::UnityEngine::Color;
            static fn get_ambientLight_Injected(ret: __il::ByRefMut<crate::UnityEngine::Color>);
            static fn get_ambientMode() -> crate::UnityEngine::Rendering::AmbientMode;
            static fn get_ambientProbe() -> crate::UnityEngine::Rendering::SphericalHarmonicsL2;
            static fn get_ambientProbe_Injected(ret: __il::ByRefMut<crate::UnityEngine::Rendering::SphericalHarmonicsL2>);
            static fn get_ambientSkyColor() -> crate::UnityEngine::Color;
            static fn get_ambientSkyColor_Injected(ret: __il::ByRefMut<crate::UnityEngine::Color>);
            static fn get_ambientSkyboxAmount() -> f32;
            static fn get_customReflection() -> __il::Gc<crate::UnityEngine::Cubemap>;
            static fn get_customReflectionTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            static fn get_customReflectionTexture_Injected() -> crate::System::IntPtr;
            static fn get_defaultReflection() -> __il::Gc<crate::UnityEngine::Cubemap>;
            static fn get_defaultReflectionMode() -> crate::UnityEngine::Rendering::DefaultReflectionMode;
            static fn get_defaultReflectionResolution() -> i32;
            static fn get_defaultReflection_Injected() -> crate::System::IntPtr;
            static fn get_flareFadeSpeed() -> f32;
            static fn get_flareStrength() -> f32;
            static fn get_fog() -> bool;
            static fn get_fogColor() -> crate::UnityEngine::Color;
            static fn get_fogColor_Injected(ret: __il::ByRefMut<crate::UnityEngine::Color>);
            static fn get_fogDensity() -> f32;
            static fn get_fogEndDistance() -> f32;
            static fn get_fogMode() -> crate::UnityEngine::FogMode;
            static fn get_fogStartDistance() -> f32;
            static fn get_haloStrength() -> f32;
            static fn get_reflectionBounces() -> i32;
            static fn get_reflectionIntensity() -> f32;
            static fn get_skybox() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_skybox_Injected() -> crate::System::IntPtr;
            static fn get_subtractiveShadowColor() -> crate::UnityEngine::Color;
            static fn get_subtractiveShadowColor_Injected(ret: __il::ByRefMut<crate::UnityEngine::Color>);
            static fn get_sun() -> __il::Gc<crate::UnityEngine::Light>;
            static fn get_sun_Injected() -> crate::System::IntPtr;
            static fn set_ambientEquatorColor(value: crate::UnityEngine::Color);
            static fn set_ambientEquatorColor_Injected(value: __il::ByRef<crate::UnityEngine::Color>);
            static fn set_ambientGroundColor(value: crate::UnityEngine::Color);
            static fn set_ambientGroundColor_Injected(value: __il::ByRef<crate::UnityEngine::Color>);
            static fn set_ambientIntensity(value: f32);
            static fn set_ambientLight(value: crate::UnityEngine::Color);
            static fn set_ambientLight_Injected(value: __il::ByRef<crate::UnityEngine::Color>);
            static fn set_ambientMode(value: crate::UnityEngine::Rendering::AmbientMode);
            static fn set_ambientProbe(value: crate::UnityEngine::Rendering::SphericalHarmonicsL2);
            static fn set_ambientProbe_Injected(value: __il::ByRef<crate::UnityEngine::Rendering::SphericalHarmonicsL2>);
            static fn set_ambientSkyColor(value: crate::UnityEngine::Color);
            static fn set_ambientSkyColor_Injected(value: __il::ByRef<crate::UnityEngine::Color>);
            static fn set_ambientSkyboxAmount(value: f32);
            static fn set_customReflection(value: __il::Gc<crate::UnityEngine::Cubemap>);
            static fn set_customReflectionTexture(value: __il::Gc<crate::UnityEngine::Texture>);
            static fn set_customReflectionTexture_Injected(value: crate::System::IntPtr);
            static fn set_defaultReflectionMode(value: crate::UnityEngine::Rendering::DefaultReflectionMode);
            static fn set_defaultReflectionResolution(value: i32);
            static fn set_flareFadeSpeed(value: f32);
            static fn set_flareStrength(value: f32);
            static fn set_fog(value: bool);
            static fn set_fogColor(value: crate::UnityEngine::Color);
            static fn set_fogColor_Injected(value: __il::ByRef<crate::UnityEngine::Color>);
            static fn set_fogDensity(value: f32);
            static fn set_fogEndDistance(value: f32);
            static fn set_fogMode(value: crate::UnityEngine::FogMode);
            static fn set_fogStartDistance(value: f32);
            static fn set_haloStrength(value: f32);
            static fn set_reflectionBounces(value: i32);
            static fn set_reflectionIntensity(value: f32);
            static fn set_skybox(value: __il::Gc<crate::UnityEngine::Material>);
            static fn set_skybox_Injected(value: crate::System::IntPtr);
            static fn set_subtractiveShadowColor(value: crate::UnityEngine::Color);
            static fn set_subtractiveShadowColor_Injected(value: __il::ByRef<crate::UnityEngine::Color>);
            static fn set_sun(value: __il::Gc<crate::UnityEngine::Light>);
            static fn set_sun_Injected(value: crate::System::IntPtr);
        }
    }
}
