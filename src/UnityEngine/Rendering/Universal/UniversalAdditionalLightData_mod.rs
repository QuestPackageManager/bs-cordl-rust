use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalAdditionalLightData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalAdditionalLightData", feature = "UnityEngine+Rendering+Universal+UniversalAdditionalLightData")]
    class UniversalAdditionalLightData: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
            crate::UnityEngine::Rendering::IAdditionalData,
        }
        fields {
            pub m_UsePipelineSettings: bool,
            pub m_Light: __il::Gc<crate::UnityEngine::Light>,
            pub m_AdditionalLightsShadowResolutionTier: i32,
            pub m_CustomShadowLayers: bool,
            pub m_LightCookieSize: crate::UnityEngine::Vector2,
            pub m_LightCookieOffset: crate::UnityEngine::Vector2,
            pub m_SoftShadowQuality: crate::UnityEngine::Rendering::Universal::SoftShadowQuality,
            pub m_RenderingLayersMask: crate::UnityEngine::RenderingLayerMask,
            pub m_ShadowRenderingLayersMask: crate::UnityEngine::RenderingLayerMask,
            pub m_Version: crate::UnityEngine::Rendering::Universal::UniversalAdditionalLightData_Version,
            pub m_LightLayerMask: crate::UnityEngine::Rendering::Universal::LightLayerEnum,
            pub m_ShadowLayerMask: crate::UnityEngine::Rendering::Universal::LightLayerEnum,
            pub m_RenderingLayers: u32,
            pub m_ShadowRenderingLayers: u32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalAdditionalLightData+Version")]
            pub Version = crate::UnityEngine::Rendering::Universal::UniversalAdditionalLightData_Version;
        }
        methods {
            ctor fn New();
            inst fn SyncLightAndShadowLayers();
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn _ctor() = ".ctor";
            inst fn get_additionalLightsShadowResolutionTier() -> i32;
            inst fn get_customShadowLayers() -> bool;
            inst fn get_light() -> __il::Gc<crate::UnityEngine::Light>;
            inst fn get_lightCookieOffset() -> crate::UnityEngine::Vector2;
            inst fn get_lightCookieSize() -> crate::UnityEngine::Vector2;
            inst fn get_lightLayerMask() -> crate::UnityEngine::Rendering::Universal::LightLayerEnum;
            inst fn get_renderingLayers() -> crate::UnityEngine::RenderingLayerMask;
            inst fn get_shadowLayerMask() -> crate::UnityEngine::Rendering::Universal::LightLayerEnum;
            inst fn get_shadowRenderingLayers() -> crate::UnityEngine::RenderingLayerMask;
            inst fn get_softShadowQuality() -> crate::UnityEngine::Rendering::Universal::SoftShadowQuality;
            inst fn get_usePipelineSettings() -> bool;
            inst fn set_customShadowLayers(value: bool);
            inst fn set_lightCookieOffset(value: crate::UnityEngine::Vector2);
            inst fn set_lightCookieSize(value: crate::UnityEngine::Vector2);
            inst fn set_lightLayerMask(value: crate::UnityEngine::Rendering::Universal::LightLayerEnum);
            inst fn set_renderingLayers(value: crate::UnityEngine::RenderingLayerMask);
            inst fn set_shadowLayerMask(value: crate::UnityEngine::Rendering::Universal::LightLayerEnum);
            inst fn set_shadowRenderingLayers(value: crate::UnityEngine::RenderingLayerMask);
            inst fn set_softShadowQuality(value: crate::UnityEngine::Rendering::Universal::SoftShadowQuality);
            inst fn set_usePipelineSettings(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalAdditionalLightData+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalAdditionalLightData/Version")]
    enum UniversalAdditionalLightData_Version: i32 {
        Count = 5i32,
        Initial = 0i32,
        RenderingLayers = 2i32,
        RenderingLayersMask = 4i32,
        SoftShadowQuality = 3i32,
    }
}
