use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IRenderPipelineResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IRenderPipelineResources", feature = "UnityEngine+Rendering+IRenderPipelineResources")]
    interface IRenderPipelineResources {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
    }
}
