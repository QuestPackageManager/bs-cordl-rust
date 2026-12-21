use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineRuntimeShaders"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineRuntimeShaders", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineRuntimeShaders")]
    class UniversalRenderPipelineRuntimeShaders: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Version: i32,
            pub m_FallbackErrorShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_BlitHDROverlay: __il::Gc<crate::UnityEngine::Shader>,
            pub m_CoreBlitPS: __il::Gc<crate::UnityEngine::Shader>,
            pub m_CoreBlitColorAndDepthPS: __il::Gc<crate::UnityEngine::Shader>,
            pub m_SamplingPS: __il::Gc<crate::UnityEngine::Shader>,
            pub m_TerrainDetailLit: __il::Gc<crate::UnityEngine::Shader>,
            pub m_TerrainDetailGrassBillboard: __il::Gc<crate::UnityEngine::Shader>,
            pub m_TerrainDetailGrass: __il::Gc<crate::UnityEngine::Shader>,
        }
        methods {
            inst fn ClearOriginalTerrainDetailShaders();
            inst fn GetOriginalTerrainDetailGrassBillboardShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn GetOriginalTerrainDetailGrassShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn GetOriginalTerrainDetailLitShader() -> __il::Gc<crate::UnityEngine::Shader>;
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn _ctor() = ".ctor";
            inst fn get_blitHDROverlay() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_coreBlitColorAndDepthPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_coreBlitPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_fallbackErrorShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_samplingPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_terrainDetailGrassBillboardShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_terrainDetailGrassShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_terrainDetailLitShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_version() -> i32;
            inst fn set_blitHDROverlay(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_coreBlitColorAndDepthPS(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_coreBlitPS(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_fallbackErrorShader(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_samplingPS(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_terrainDetailGrassBillboardShader(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_terrainDetailGrassShader(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_terrainDetailLitShader(value: __il::Gc<crate::UnityEngine::Shader>);
        }
    }
}
