use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShaderStrippingSetting")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShaderStrippingSetting", feature = "UnityEngine+Rendering+ShaderStrippingSetting")]
    class ShaderStrippingSetting: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
        fields {
            pub m_Version: crate::UnityEngine::Rendering::ShaderStrippingSetting_Version,
            pub m_ExportShaderVariants: bool,
            pub m_ShaderVariantLogLevel: crate::UnityEngine::Rendering::ShaderVariantLogLevel,
            pub m_StripRuntimeDebugShaders: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ShaderStrippingSetting+Version")]
            pub Version = crate::UnityEngine::Rendering::ShaderStrippingSetting_Version;
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn _ctor() = ".ctor";
            inst fn get_exportShaderVariants() -> bool;
            inst fn get_shaderVariantLogLevel() -> crate::UnityEngine::Rendering::ShaderVariantLogLevel;
            inst fn get_stripRuntimeDebugShaders() -> bool;
            inst fn get_version() -> i32;
            inst fn set_exportShaderVariants(value: bool);
            inst fn set_shaderVariantLogLevel(value: crate::UnityEngine::Rendering::ShaderVariantLogLevel);
            inst fn set_stripRuntimeDebugShaders(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShaderStrippingSetting+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShaderStrippingSetting/Version")]
    enum ShaderStrippingSetting_Version: i32 {
        Initial = 0i32,
    }
}
