use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LightData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightData", feature = "UnityEngine+Rendering+Universal+LightData")]
    struct LightData {
        fields {
            pub frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>,
        }
        methods {
            inst fn _ctor(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>) = ".ctor";
            inst fn get_additionalLightsCount() -> i32 as __il::ByRefMut<i32>;
            inst fn get_mainLightIndex() -> i32 as __il::ByRefMut<i32>;
            inst fn get_maxPerObjectAdditionalLightsCount() -> i32 as __il::ByRefMut<i32>;
            inst fn get_reflectionProbeAtlas() -> bool as __il::ByRefMut<bool>;
            inst fn get_reflectionProbeBlending() -> bool as __il::ByRefMut<bool>;
            inst fn get_reflectionProbeBoxProjection() -> bool as __il::ByRefMut<bool>;
            inst fn get_shadeAdditionalLightsPerVertex() -> bool as __il::ByRefMut<bool>;
            inst fn get_supportsAdditionalLights() -> bool as __il::ByRefMut<bool>;
            inst fn get_supportsLightLayers() -> bool as __il::ByRefMut<bool>;
            inst fn get_supportsMixedLighting() -> bool as __il::ByRefMut<bool>;
            inst fn get_universalLightData() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>;
            inst fn get_visibleLights() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight> as __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>>;
        }
    }
}
