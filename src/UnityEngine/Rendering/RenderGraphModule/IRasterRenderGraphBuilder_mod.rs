use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+IRasterRenderGraphBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "IRasterRenderGraphBuilder", feature = "UnityEngine+Rendering+RenderGraphModule+IRasterRenderGraphBuilder")]
    interface IRasterRenderGraphBuilder, contract = IRasterRenderGraphBuilder_Methods {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder,
            crate::UnityEngine::Rendering::RenderGraphModule::IRenderAttachmentRenderGraphBuilder,
        }
        methods {
            virtual(5) fn SetExtendedFeatureFlags(extendedFeatureFlags: crate::UnityEngine::Rendering::RenderGraphModule::ExtendedFeatureFlags);
            virtual(0) fn SetInputAttachment_TextureHandle_i32_AccessFlags0(tex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, index: i32, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) = "SetInputAttachment";
            virtual(1) fn SetInputAttachment_i32_i32_1(tex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, index: i32, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32) = "SetInputAttachment";
            virtual(6) fn SetRenderFunc<PassData>(renderFunc: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderFunc_2<PassData, crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext>>);
            virtual(4) fn SetShadingRateCombiner(stage: crate::UnityEngine::Rendering::ShadingRateCombinerStage, combiner: crate::UnityEngine::Rendering::ShadingRateCombiner);
            virtual(3) fn SetShadingRateFragmentSize(shadingRateFragmentSize: crate::UnityEngine::Rendering::ShadingRateFragmentSize);
            virtual(2) fn SetShadingRateImageAttachment(tex: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
        }
    }
}
