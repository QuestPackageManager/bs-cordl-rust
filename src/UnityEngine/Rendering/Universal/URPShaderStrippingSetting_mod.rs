use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+URPShaderStrippingSetting")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "URPShaderStrippingSetting", feature = "UnityEngine+Rendering+Universal+URPShaderStrippingSetting")]
    class URPShaderStrippingSetting: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
        fields {
            pub m_Version: crate::UnityEngine::Rendering::Universal::URPShaderStrippingSetting_Version,
            pub m_StripUnusedPostProcessingVariants: bool,
            pub m_StripUnusedVariants: bool,
            pub m_StripScreenCoordOverrideVariants: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+URPShaderStrippingSetting+Version")]
            pub Version = crate::UnityEngine::Rendering::Universal::URPShaderStrippingSetting_Version;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_stripScreenCoordOverrideVariants() -> bool;
            inst fn get_stripUnusedPostProcessingVariants() -> bool;
            inst fn get_stripUnusedVariants() -> bool;
            inst fn get_version() -> i32;
            inst fn set_stripScreenCoordOverrideVariants(value: bool);
            inst fn set_stripUnusedPostProcessingVariants(value: bool);
            inst fn set_stripUnusedVariants(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+URPShaderStrippingSetting+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "URPShaderStrippingSetting/Version")]
    enum URPShaderStrippingSetting_Version: i32 {
        Initial = 0i32,
    }
}
