use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalLightData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalLightData", feature = "UnityEngine+Rendering+Universal+UniversalLightData")]
    class UniversalLightData: crate::UnityEngine::Rendering::ContextItem {
        fields {
            pub mainLightIndex: i32,
            pub additionalLightsCount: i32,
            pub maxPerObjectAdditionalLightsCount: i32,
            pub visibleLights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>,
            pub shadeAdditionalLightsPerVertex: bool,
            pub supportsMixedLighting: bool,
            pub reflectionProbeBoxProjection: bool,
            pub reflectionProbeBlending: bool,
            pub reflectionProbeAtlas: bool,
            pub supportsLightLayers: bool,
            pub supportsAdditionalLights: bool,
        }
        methods {
            ctor fn New();
            virtual(4) fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
