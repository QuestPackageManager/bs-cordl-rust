use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+URPTerrainShaderSetting")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "URPTerrainShaderSetting", feature = "UnityEngine+Rendering+Universal+URPTerrainShaderSetting")]
    class URPTerrainShaderSetting: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
        fields {
            pub m_Version: crate::UnityEngine::Rendering::Universal::URPTerrainShaderSetting_Version,
            pub m_IncludeTerrainShaders: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+URPTerrainShaderSetting+Version")]
            pub Version = crate::UnityEngine::Rendering::Universal::URPTerrainShaderSetting_Version;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_includeTerrainShaders() -> bool;
            inst fn get_version() -> i32;
            inst fn set_includeTerrainShaders(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+URPTerrainShaderSetting+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "URPTerrainShaderSetting/Version")]
    enum URPTerrainShaderSetting_Version: i32 {
        Initial = 0i32,
    }
}
