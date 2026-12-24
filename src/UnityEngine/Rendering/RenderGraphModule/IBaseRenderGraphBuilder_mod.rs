use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+IBaseRenderGraphBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "IBaseRenderGraphBuilder", feature = "UnityEngine+Rendering+RenderGraphModule+IBaseRenderGraphBuilder")]
    interface IBaseRenderGraphBuilder, contract = IBaseRenderGraphBuilder_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(12) fn AllowGlobalStateModification(value: bool);
            virtual(11) fn AllowPassCulling(value: bool);
            virtual(7) fn CreateTransientBuffer_ByRef0(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferDesc>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "CreateTransientBuffer";
            virtual(8) fn CreateTransientBuffer_ByRef1(computebuffer: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "CreateTransientBuffer";
            virtual(5) fn CreateTransientTexture_ByRef0(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateTransientTexture";
            virtual(6) fn CreateTransientTexture_ByRef1(texture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateTransientTexture";
            virtual(10) fn EnableAsyncCompute(value: bool);
            virtual(13) fn EnableFoveatedRasterization(value: bool);
            virtual(14) fn GenerateDebugData(value: bool);
            virtual(3) fn SetGlobalTextureAfterPass(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, propertyId: i32);
            virtual(2) fn UseAllGlobalTextures(enable: bool);
            virtual(4) fn UseBuffer(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle>, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle;
            virtual(1) fn UseGlobalTexture(propertyId: i32, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags);
            virtual(9) fn UseRendererList(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>);
            virtual(0) fn UseTexture(input: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags);
        }
    }
}
