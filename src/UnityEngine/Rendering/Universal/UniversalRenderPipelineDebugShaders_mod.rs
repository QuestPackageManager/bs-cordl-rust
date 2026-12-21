use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineDebugShaders")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineDebugShaders", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineDebugShaders")]
    class UniversalRenderPipelineDebugShaders: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_DebugReplacementPS: __il::Gc<crate::UnityEngine::Shader>,
            pub m_HdrDebugViewPS: __il::Gc<crate::UnityEngine::Shader>,
            pub m_ProbeVolumeSamplingDebugComputeShader: __il::Gc<crate::UnityEngine::ComputeShader>,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn _ctor() = ".ctor";
            inst fn get_debugReplacementPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_hdrDebugViewPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_probeVolumeSamplingDebugComputeShader() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_version() -> i32;
            inst fn set_debugReplacementPS(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_hdrDebugViewPS(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_probeVolumeSamplingDebugComputeShader(value: __il::Gc<crate::UnityEngine::ComputeShader>);
        }
    }
}
