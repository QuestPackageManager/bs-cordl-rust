use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRendererResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRendererResources", feature = "UnityEngine+Rendering+Universal+UniversalRendererResources")]
    class UniversalRendererResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Version: i32,
            pub m_CopyDepthPS: __il::Gc<crate::UnityEngine::Shader>,
            pub m_CameraMotionVector: __il::Gc<crate::UnityEngine::Shader>,
            pub m_StencilDeferredPS: __il::Gc<crate::UnityEngine::Shader>,
            pub m_ClusterDeferred: __il::Gc<crate::UnityEngine::Shader>,
            pub m_StencilDitherMaskSeedPS: __il::Gc<crate::UnityEngine::Shader>,
            pub m_DBufferClear: __il::Gc<crate::UnityEngine::Shader>,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn _ctor() = ".ctor";
            inst fn get_cameraMotionVector() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_clusterDeferred() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_copyDepthPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_decalDBufferClear() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_stencilDeferredPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_stencilDitherMaskSeedPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_version() -> i32;
            inst fn set_cameraMotionVector(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_clusterDeferred(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_copyDepthPS(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_decalDBufferClear(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_stencilDeferredPS(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_stencilDitherMaskSeedPS(value: __il::Gc<crate::UnityEngine::Shader>);
        }
    }
}
