use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IndirectBufferContextHandles")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IndirectBufferContextHandles", feature = "UnityEngine+Rendering+IndirectBufferContextHandles")]
    struct IndirectBufferContextHandles {
        fields {
            pub instanceBuffer: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub instanceInfoBuffer: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub dispatchArgsBuffer: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub drawArgsBuffer: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub drawInfoBuffer: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
        }
        methods {
            inst fn UseForOcclusionTest(builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder>);
        }
    }
}
