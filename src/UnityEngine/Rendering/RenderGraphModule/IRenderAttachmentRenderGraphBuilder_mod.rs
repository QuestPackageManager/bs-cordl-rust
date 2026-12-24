use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+IRenderAttachmentRenderGraphBuilder"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "IRenderAttachmentRenderGraphBuilder", feature = "UnityEngine+Rendering+RenderGraphModule+IRenderAttachmentRenderGraphBuilder")]
    interface IRenderAttachmentRenderGraphBuilder, contract = IRenderAttachmentRenderGraphBuilder_Methods {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder,
        }
        methods {
            virtual(4) fn SetRandomAccessAttachment(tex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, index: i32, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            virtual(2) fn SetRenderAttachmentDepth_TextureHandle_AccessFlags0(tex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) = "SetRenderAttachmentDepth";
            virtual(3) fn SetRenderAttachmentDepth_i32_i32_1(tex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32) = "SetRenderAttachmentDepth";
            virtual(0) fn SetRenderAttachment_TextureHandle_i32_AccessFlags0(tex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, index: i32, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) = "SetRenderAttachment";
            virtual(1) fn SetRenderAttachment_i32_i32_1(tex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, index: i32, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32) = "SetRenderAttachment";
            virtual(5) fn UseBufferRandomAccess_AccessFlags0(tex: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle, index: i32, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "UseBufferRandomAccess";
            virtual(6) fn UseBufferRandomAccess__cordl_bool_AccessFlags1(tex: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle, index: i32, preserveCounterValue: bool, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "UseBufferRandomAccess";
        }
    }
}
