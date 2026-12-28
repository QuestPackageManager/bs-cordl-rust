use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphGlobalSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderGraphGlobalSettings", feature = "UnityEngine+Rendering+RenderGraphGlobalSettings")]
    class RenderGraphGlobalSettings: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
        fields {
            pub m_version: crate::UnityEngine::Rendering::RenderGraphGlobalSettings_Version,
            pub m_EnableCompilationCaching: bool,
            pub m_EnableValidityChecks: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphGlobalSettings+Version")]
            pub Version = crate::UnityEngine::Rendering::RenderGraphGlobalSettings_Version;
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_version() -> i32 = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_version";
            inst fn _ctor() = ".ctor";
            inst fn get_enableCompilationCaching() -> bool;
            inst fn get_enableValidityChecks() -> bool;
            inst fn set_enableCompilationCaching(value: bool);
            inst fn set_enableValidityChecks(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphGlobalSettings+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderGraphGlobalSettings/Version")]
    enum RenderGraphGlobalSettings_Version: i32 {
        Initial = 0i32,
        Count = 1i32,
        ;
        Last = Initial,
    }
}
