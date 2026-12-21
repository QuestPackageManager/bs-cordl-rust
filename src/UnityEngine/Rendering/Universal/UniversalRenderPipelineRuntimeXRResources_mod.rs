use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineRuntimeXRResources"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineRuntimeXRResources", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineRuntimeXRResources")]
    class UniversalRenderPipelineRuntimeXRResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_xrOcclusionMeshPS: __il::Gc<crate::UnityEngine::Shader>,
            pub m_xrMirrorViewPS: __il::Gc<crate::UnityEngine::Shader>,
            pub m_xrMotionVector: __il::Gc<crate::UnityEngine::Shader>,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn _ctor() = ".ctor";
            inst fn get_valid() -> bool;
            inst fn get_version() -> i32;
            inst fn get_xrMirrorViewPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_xrMotionVector() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_xrOcclusionMeshPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn set_xrMirrorViewPS(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_xrMotionVector(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_xrOcclusionMeshPS(value: __il::Gc<crate::UnityEngine::Shader>);
        }
    }
}
