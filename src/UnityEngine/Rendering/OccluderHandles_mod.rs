use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OccluderHandles")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OccluderHandles", feature = "UnityEngine+Rendering+OccluderHandles")]
    struct OccluderHandles {
        fields {
            pub occluderDepthPyramid: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub occlusionDebugOverlay: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
        }
        methods {
            inst fn IsValid() -> bool;
            inst fn UseForOccluderUpdate(builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder>);
            inst fn UseForOcclusionTest(builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder>);
        }
    }
}
