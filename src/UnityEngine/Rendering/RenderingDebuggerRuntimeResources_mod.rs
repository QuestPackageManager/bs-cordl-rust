use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderingDebuggerRuntimeResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderingDebuggerRuntimeResources", feature = "UnityEngine+Rendering+RenderingDebuggerRuntimeResources")]
    class RenderingDebuggerRuntimeResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_version: crate::UnityEngine::Rendering::RenderingDebuggerRuntimeResources_Version,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderingDebuggerRuntimeResources+Version")]
            pub Version = crate::UnityEngine::Rendering::RenderingDebuggerRuntimeResources_Version;
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_version() -> i32 = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_version";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderingDebuggerRuntimeResources+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderingDebuggerRuntimeResources/Version")]
    enum RenderingDebuggerRuntimeResources_Version: i32 {
        Initial = 0i32,
        Count = 1i32,
        ;
        Last = Initial,
    }
}
