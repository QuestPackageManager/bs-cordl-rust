use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+ResourceUnversionedData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "ResourceUnversionedData", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+ResourceUnversionedData")]
    struct ResourceUnversionedData {
        fields {
            pub isImported: bool,
            pub isShared: bool,
            pub tag: i32,
            pub lastUsePassID: i32,
            pub lastWritePassID: i32,
            pub firstUsePassID: i32,
            pub memoryLess: bool,
            pub width: i32,
            pub height: i32,
            pub volumeDepth: i32,
            pub msaaSamples: i32,
            pub graphicsFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub latestVersionNumber: i32,
            pub clear: bool,
            pub discard: bool,
            pub bindMS: bool,
            pub textureUVOrigin: crate::UnityEngine::Rendering::RenderGraphModule::TextureUVOriginSelection,
        }
        methods {
            inst fn GetName(ctx: __il::Gc<__il::Il2CppObject>, h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> __il::Gc<__il::Il2CppString>;
            inst fn InitializeNullResource();
            inst fn _ctor_IRenderGraphResource__cordl_bool1(rll: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResource>, _cordl__: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::BufferDesc>, isResourceShared: bool) = ".ctor";
            inst fn _ctor_IRenderGraphResource__cordl_bool2(rll: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResource>, _cordl__: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::RayTracingAccelerationStructureDesc>, isResourceShared: bool) = ".ctor";
            inst fn _ctor_TextureResource_ByRefMut__cordl_bool0(rll: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::TextureResource>, info: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::RenderTargetInfo>, desc: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, isResourceShared: bool) = ".ctor";
        }
    }
}
