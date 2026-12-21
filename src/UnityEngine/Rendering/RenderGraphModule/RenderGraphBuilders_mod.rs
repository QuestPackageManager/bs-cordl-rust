use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphBuilders")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphBuilders", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphBuilders")]
    class RenderGraphBuilders: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder,
            crate::UnityEngine::Rendering::RenderGraphModule::IComputeRenderGraphBuilder,
            crate::UnityEngine::Rendering::RenderGraphModule::IRasterRenderGraphBuilder,
            crate::UnityEngine::Rendering::RenderGraphModule::IRenderAttachmentRenderGraphBuilder,
            crate::UnityEngine::Rendering::RenderGraphModule::IUnsafeRenderGraphBuilder,
        }
        fields {
            pub m_RenderPass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>,
            pub m_Resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>,
            pub m_RenderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>,
            pub m_Disposed: bool,
        }
        methods {
            inst fn AllowGlobalStateModification(value: bool);
            inst fn AllowPassCulling(value: bool);
            inst fn CheckFrameBufferFetchEmulationIsSupported(tex: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn CheckNotUseFragment(tex: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn CheckResource(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, checkTransientReadWrite: bool);
            inst fn CheckTextureUVOriginIsValid(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, texRes: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::TextureResource>);
            inst fn CheckUseFragment(tex: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, isDepth: bool);
            inst fn CheckWriteTo(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>);
            inst fn CreateTransientBuffer_ByRef0(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferDesc>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "CreateTransientBuffer";
            inst fn CreateTransientBuffer_ByRef1(computebuffer: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "CreateTransientBuffer";
            inst fn CreateTransientTexture_ByRef0(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateTransientTexture";
            inst fn CreateTransientTexture_ByRef1(texture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateTransientTexture";
            inst fn Dispose_0() = "Dispose";
            virtual(36) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EnableAsyncCompute(value: bool);
            inst fn EnableFoveatedRasterization(value: bool);
            inst fn GenerateDebugData(value: bool);
            ctor fn New();
            inst fn SetExtendedFeatureFlags(extendedFeatureFlags: crate::UnityEngine::Rendering::RenderGraphModule::ExtendedFeatureFlags);
            inst fn SetGlobalTextureAfterPass(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, propertyId: i32);
            inst fn SetInputAttachment(tex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, index: i32, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32);
            inst fn SetRandomAccessAttachment(input: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, index: i32, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn SetRenderAttachment(tex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, index: i32, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32);
            inst fn SetRenderAttachmentDepth(tex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32);
            inst fn SetRenderFunc_BaseRenderFunc_2_0<PassData>(renderFunc: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderFunc_2<PassData, __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::ComputeGraphContext>>>) = "SetRenderFunc";
            inst fn SetRenderFunc_BaseRenderFunc_2_1<PassData>(renderFunc: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderFunc_2<PassData, crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext>>) = "SetRenderFunc";
            inst fn SetRenderFunc_BaseRenderFunc_2_2<PassData>(renderFunc: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderFunc_2<PassData, __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::UnsafeGraphContext>>>) = "SetRenderFunc";
            inst fn SetShadingRateCombiner(stage: crate::UnityEngine::Rendering::ShadingRateCombinerStage, combiner: crate::UnityEngine::Rendering::ShadingRateCombiner);
            inst fn SetShadingRateFragmentSize(shadingRateFragmentSize: crate::UnityEngine::Rendering::ShadingRateFragmentSize);
            inst fn SetShadingRateImageAttachment(tex: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn Setup(renderPass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>);
            inst fn UnityEngine_Rendering_RenderGraphModule_IBaseRenderGraphBuilder_CreateTransientBuffer_ByRef0(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferDesc>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "UnityEngine.Rendering.RenderGraphModule.IBaseRenderGraphBuilder.CreateTransientBuffer";
            inst fn UnityEngine_Rendering_RenderGraphModule_IBaseRenderGraphBuilder_CreateTransientBuffer_ByRef1(computebuffer: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "UnityEngine.Rendering.RenderGraphModule.IBaseRenderGraphBuilder.CreateTransientBuffer";
            inst fn UnityEngine_Rendering_RenderGraphModule_IBaseRenderGraphBuilder_CreateTransientTexture_ByRef0(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "UnityEngine.Rendering.RenderGraphModule.IBaseRenderGraphBuilder.CreateTransientTexture";
            inst fn UnityEngine_Rendering_RenderGraphModule_IBaseRenderGraphBuilder_CreateTransientTexture_ByRef1(texture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "UnityEngine.Rendering.RenderGraphModule.IBaseRenderGraphBuilder.CreateTransientTexture";
            inst fn UnityEngine_Rendering_RenderGraphModule_IBaseRenderGraphBuilder_SetGlobalTextureAfterPass(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, propertyId: i32) = "UnityEngine.Rendering.RenderGraphModule.IBaseRenderGraphBuilder.SetGlobalTextureAfterPass";
            inst fn UnityEngine_Rendering_RenderGraphModule_IBaseRenderGraphBuilder_UseBuffer(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle>, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "UnityEngine.Rendering.RenderGraphModule.IBaseRenderGraphBuilder.UseBuffer";
            inst fn UnityEngine_Rendering_RenderGraphModule_IBaseRenderGraphBuilder_UseRendererList(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>) = "UnityEngine.Rendering.RenderGraphModule.IBaseRenderGraphBuilder.UseRendererList";
            inst fn UnityEngine_Rendering_RenderGraphModule_IBaseRenderGraphBuilder_UseTexture(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) = "UnityEngine.Rendering.RenderGraphModule.IBaseRenderGraphBuilder.UseTexture";
            inst fn UnityEngine_Rendering_RenderGraphModule_IRasterRenderGraphBuilder_SetShadingRateImageAttachment(tex: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) = "UnityEngine.Rendering.RenderGraphModule.IRasterRenderGraphBuilder.SetShadingRateImageAttachment";
            inst fn UseAllGlobalTextures(enable: bool);
            inst fn UseBuffer(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle>, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle;
            inst fn UseBufferRandomAccess_AccessFlags0(input: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle, index: i32, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "UseBufferRandomAccess";
            inst fn UseBufferRandomAccess__cordl_bool_AccessFlags1(input: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle, index: i32, preserveCounterValue: bool, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "UseBufferRandomAccess";
            inst fn UseGlobalTexture(propertyId: i32, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags);
            inst fn UseRendererList(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>);
            inst fn UseResource(inputHandle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) -> crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle;
            inst fn UseTexture(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags);
            inst fn UseTransientResource(inputHandle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle;
            inst fn _ctor() = ".ctor";
        }
    }
}
