use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderingData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderingData", feature = "UnityEngine+Rendering+Universal+RenderingData")]
    struct RenderingData {
        fields {
            pub frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>,
            pub cameraData: crate::UnityEngine::Rendering::Universal::CameraData,
            pub lightData: crate::UnityEngine::Rendering::Universal::LightData,
            pub shadowData: crate::UnityEngine::Rendering::Universal::ShadowData,
            pub postProcessingData: crate::UnityEngine::Rendering::Universal::PostProcessingData,
        }
        methods {
            inst fn _ctor(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>) = ".ctor";
            inst fn get_commandBuffer() -> __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>;
            inst fn get_cullResults() -> __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>;
            inst fn get_perObjectData() -> __il::ByRefMut<crate::UnityEngine::Rendering::PerObjectData>;
            inst fn get_postProcessingEnabled() -> __il::ByRefMut<bool>;
            inst fn get_supportsDynamicBatching() -> __il::ByRefMut<bool>;
            inst fn get_universalRenderingData() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>;
        }
    }
}
