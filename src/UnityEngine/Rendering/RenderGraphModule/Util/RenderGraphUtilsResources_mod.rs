use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtilsResources"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.Util", "RenderGraphUtilsResources", feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtilsResources")]
    class RenderGraphUtilsResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Version: crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtilsResources_Version,
            pub m_CoreCopyPS: __il::Gc<crate::UnityEngine::Shader>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtilsResources+Version")]
            pub Version = crate::UnityEngine::Rendering::RenderGraphModule::Util::RenderGraphUtilsResources_Version;
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_version() -> i32 = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_version";
            inst fn _ctor() = ".ctor";
            inst fn get_coreCopyPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn set_coreCopyPS(value: __il::Gc<crate::UnityEngine::Shader>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+Util+RenderGraphUtilsResources+Version"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.Util", "RenderGraphUtilsResources/Version")]
    enum RenderGraphUtilsResources_Version: i32 {
        Initial = 0i32,
        Count = 1i32,
        ;
        Latest = Initial,
    }
}
