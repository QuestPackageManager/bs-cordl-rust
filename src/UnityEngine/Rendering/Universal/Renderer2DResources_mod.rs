use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Renderer2DResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "Renderer2DResources", feature = "UnityEngine+Rendering+Universal+Renderer2DResources")]
    class Renderer2DResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Version: i32,
            pub m_LightShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_ProjectedShadowShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_SpriteShadowShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_SpriteUnshadowShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_GeometryShadowShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_GeometryUnshadowShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_FallOffLookup: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_CopyDepthPS: __il::Gc<crate::UnityEngine::Shader>,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn _ctor() = ".ctor";
            inst fn get_copyDepthPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_fallOffLookup() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn get_geometryShadowShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_geometryUnshadowShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_lightShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_projectedShadowShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_spriteShadowShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_spriteUnshadowShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_version() -> i32;
            inst fn set_copyDepthPS(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_fallOffLookup(value: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn set_geometryShadowShader(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_geometryUnshadowShader(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_lightShader(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_projectedShadowShader(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_spriteShadowShader(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_spriteUnshadowShader(value: __il::Gc<crate::UnityEngine::Shader>);
        }
    }
}
