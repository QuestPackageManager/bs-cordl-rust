use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphBuilder", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphBuilder")]
    struct RenderGraphBuilder {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_RenderPass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>,
            pub m_Resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>,
            pub m_RenderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>,
            pub m_Disposed: bool,
        }
        methods {
            inst fn AllowPassCulling(value: bool);
            inst fn AllowRendererListCulling(value: bool);
            inst fn CheckResource(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, checkTransientReadWrite: bool);
            inst fn CreateTransientBuffer_ByRef0(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferDesc>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "CreateTransientBuffer";
            inst fn CreateTransientBuffer_ByRef1(graphicsbuffer: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "CreateTransientBuffer";
            inst fn CreateTransientTexture_ByRef0(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateTransientTexture";
            inst fn CreateTransientTexture_ByRef1(texture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateTransientTexture";
            inst fn DependsOn(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EnableAsyncCompute(value: bool);
            inst fn EnableFoveatedRasterization(value: bool);
            inst fn GenerateDebugData(value: bool);
            inst fn ReadBuffer(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle;
            inst fn ReadRayTracingAccelerationStructure(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RayTracingAccelerationStructureHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::RayTracingAccelerationStructureHandle;
            inst fn ReadTexture(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn ReadWriteTexture(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn SetRenderFunc<PassData>(renderFunc: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderFunc_2<PassData, crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphContext>>);
            inst fn UseColorBuffer(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, index: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn UseDepthBuffer(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, flags: crate::UnityEngine::Rendering::RenderGraphModule::DepthAccess) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn UseRendererList(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle;
            inst fn WriteBuffer(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle;
            inst fn WriteRayTracingAccelerationStructure(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RayTracingAccelerationStructureHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::RayTracingAccelerationStructureHandle;
            inst fn WriteTexture(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn _ctor(renderPass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>) = ".ctor";
        }
    }
}
