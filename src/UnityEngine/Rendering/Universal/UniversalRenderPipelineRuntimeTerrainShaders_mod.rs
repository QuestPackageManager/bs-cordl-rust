use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineRuntimeTerrainShaders"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineRuntimeTerrainShaders", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineRuntimeTerrainShaders")]
    class UniversalRenderPipelineRuntimeTerrainShaders: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Version: i32,
            pub m_TerrainDetailLit: __il::Gc<crate::UnityEngine::Shader>,
            pub m_TerrainDetailGrassBillboard: __il::Gc<crate::UnityEngine::Shader>,
            pub m_TerrainDetailGrass: __il::Gc<crate::UnityEngine::Shader>,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn _ctor() = ".ctor";
            inst fn get_terrainDetailGrassBillboardShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_terrainDetailGrassShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_terrainDetailLitShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_version() -> i32;
            inst fn set_terrainDetailGrassBillboardShader(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_terrainDetailGrassShader(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_terrainDetailLitShader(value: __il::Gc<crate::UnityEngine::Shader>);
        }
    }
}
