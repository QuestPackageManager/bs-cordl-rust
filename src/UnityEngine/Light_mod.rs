use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Light")]
cordl_type! {
    #[il2cpp("UnityEngine", "Light", feature = "UnityEngine+Light")]
    class Light: crate::UnityEngine::Behaviour, marker = UnityObject {
        fields {
            pub _shape_k__BackingField: crate::UnityEngine::LightShape,
            pub m_BakedIndex: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ShadowResolution() -> crate::UnityEngine::Rendering::LightShadowResolution;
            static fn get_ShadowResolution_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Rendering::LightShadowResolution;
            inst fn get_areaSize() -> crate::UnityEngine::Vector2;
            static fn get_areaSize_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_bakingOutput() -> crate::UnityEngine::LightBakingOutput;
            static fn get_bakingOutput_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::LightBakingOutput>);
            inst fn get_bounceIntensity() -> f32;
            static fn get_bounceIntensity_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_colorTemperature() -> f32;
            static fn get_colorTemperature_Injected(_unity_self: crate::System::IntPtr) -> f32;
            static fn get_color_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Color>);
            inst fn get_cookie() -> __il::Gc<crate::UnityEngine::Texture>;
            inst fn get_cookieSize2D() -> crate::UnityEngine::Vector2;
            static fn get_cookieSize2D_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn get_cookie_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_dilatedRange() -> f32;
            static fn get_dilatedRange_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_enableSpotReflector() -> bool;
            static fn get_enableSpotReflector_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_innerSpotAngle() -> f32;
            static fn get_innerSpotAngle_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_intensity() -> f32;
            static fn get_intensity_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_luxAtDistance() -> f32;
            static fn get_luxAtDistance_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_range() -> f32;
            static fn get_range_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_shadowBias() -> f32;
            static fn get_shadowBias_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_shadowNearPlane() -> f32;
            static fn get_shadowNearPlane_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_shadowNormalBias() -> f32;
            static fn get_shadowNormalBias_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_shadowResolution() -> crate::UnityEngine::Rendering::LightShadowResolution;
            inst fn get_shadowStrength() -> f32;
            static fn get_shadowStrength_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_shadows() -> crate::UnityEngine::LightShadows;
            static fn get_shadows_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::LightShadows;
            inst fn get_spotAngle() -> f32;
            static fn get_spotAngle_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_type() -> crate::UnityEngine::LightType;
            static fn get_type_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::LightType;
            inst fn get_useColorTemperature() -> bool;
            static fn get_useColorTemperature_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn set_color(value: crate::UnityEngine::Color);
            static fn set_color_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Color>);
            inst fn set_intensity(value: f32);
            static fn set_intensity_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_renderingLayerMask(value: i32);
            static fn set_renderingLayerMask_Injected(_unity_self: crate::System::IntPtr, value: i32);
        }
    }
}
