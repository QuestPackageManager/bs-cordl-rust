use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderRequestBatcherContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderRequestBatcherContext", feature = "UnityEngine+Rendering+RenderRequestBatcherContext")]
    struct RenderRequestBatcherContext {
        fields {
            pub commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
        }
    }
}
