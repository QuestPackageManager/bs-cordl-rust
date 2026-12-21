use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VrsRenderPipelineRuntimeResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VrsRenderPipelineRuntimeResources", feature = "UnityEngine+Rendering+VrsRenderPipelineRuntimeResources")]
    class VrsRenderPipelineRuntimeResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_TextureComputeShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_VisualizationShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_VisualizationLookupTable: __il::Gc<crate::UnityEngine::Rendering::VrsLut>,
            pub m_ConversionLookupTable: __il::Gc<crate::UnityEngine::Rendering::VrsLut>,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn _ctor() = ".ctor";
            inst fn get_conversionLookupTable() -> __il::Gc<crate::UnityEngine::Rendering::VrsLut>;
            inst fn get_textureComputeShader() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_version() -> i32;
            inst fn get_visualizationLookupTable() -> __il::Gc<crate::UnityEngine::Rendering::VrsLut>;
            inst fn get_visualizationShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn set_conversionLookupTable(value: __il::Gc<crate::UnityEngine::Rendering::VrsLut>);
            inst fn set_textureComputeShader(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_visualizationLookupTable(value: __il::Gc<crate::UnityEngine::Rendering::VrsLut>);
            inst fn set_visualizationShader(value: __il::Gc<crate::UnityEngine::Shader>);
        }
    }
}
