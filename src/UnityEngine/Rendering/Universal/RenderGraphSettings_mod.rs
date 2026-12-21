use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderGraphSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderGraphSettings", feature = "UnityEngine+Rendering+Universal+RenderGraphSettings")]
    class RenderGraphSettings: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
        fields {
            pub m_Version: crate::UnityEngine::Rendering::Universal::RenderGraphSettings_Version,
            pub m_EnableRenderCompatibilityMode: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+RenderGraphSettings+Version")]
            pub Version = crate::UnityEngine::Rendering::Universal::RenderGraphSettings_Version;
        }
        methods {
            ctor fn New();
            inst fn SetCompatibilityModeFromUpgrade(value: bool);
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn _ctor() = ".ctor";
            inst fn get_enableRenderCompatibilityMode() -> bool;
            inst fn get_version() -> i32;
            inst fn set_enableRenderCompatibilityMode(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderGraphSettings+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderGraphSettings/Version")]
    enum RenderGraphSettings_Version: i32 {
        Initial = 0i32,
    }
}
