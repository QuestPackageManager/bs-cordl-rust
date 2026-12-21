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
            inst fn get_additionalLightsCount() -> __il::ByRefMut<i32>;
            inst fn get_mainLightIndex() -> __il::ByRefMut<i32>;
            inst fn get_maxPerObjectAdditionalLightsCount() -> __il::ByRefMut<i32>;
            inst fn get_reflectionProbeAtlas() -> __il::ByRefMut<bool>;
            inst fn get_reflectionProbeBlending() -> __il::ByRefMut<bool>;
            inst fn get_reflectionProbeBoxProjection() -> __il::ByRefMut<bool>;
            inst fn get_shadeAdditionalLightsPerVertex() -> __il::ByRefMut<bool>;
            inst fn get_supportsAdditionalLights() -> __il::ByRefMut<bool>;
            inst fn get_supportsLightLayers() -> __il::ByRefMut<bool>;
            inst fn get_supportsMixedLighting() -> __il::ByRefMut<bool>;
            inst fn get_universalLightData() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>;
            inst fn get_visibleLights() -> __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>>;
        }
    }
}
