use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+OnTilePostProcessResource")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "OnTilePostProcessResource", feature = "UnityEngine+Rendering+Universal+OnTilePostProcessResource")]
    class OnTilePostProcessResource: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Version: i32,
            pub m_UberPostShader: __il::Gc<crate::UnityEngine::Shader>,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn _ctor() = ".ctor";
            inst fn get_uberPostShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_version() -> i32;
            inst fn set_uberPostShader(value: __il::Gc<crate::UnityEngine::Shader>);
        }
    }
}
