use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineRuntimeTextures"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineRuntimeTextures", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineRuntimeTextures")]
    class UniversalRenderPipelineRuntimeTextures: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Version: i32,
            pub m_BlueNoise64LTex: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_BayerMatrixTex: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_DebugFontTex: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_StencilDitherTex: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn _ctor() = ".ctor";
            inst fn get_bayerMatrixTex() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn get_blueNoise64LTex() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn get_debugFontTexture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn get_stencilDitherTex() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn get_version() -> i32;
            inst fn set_bayerMatrixTex(value: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn set_blueNoise64LTex(value: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn set_debugFontTexture(value: __il::Gc<crate::UnityEngine::Texture2D>);
        }
    }
}
