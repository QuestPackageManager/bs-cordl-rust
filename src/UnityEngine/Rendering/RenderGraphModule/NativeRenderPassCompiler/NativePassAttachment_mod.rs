use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativePassAttachment"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "NativePassAttachment", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativePassAttachment")]
    struct NativePassAttachment {
        fields {
            pub handle: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle,
            pub loadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction,
            pub storeAction: crate::UnityEngine::Rendering::RenderBufferStoreAction,
            pub memoryless: bool,
            pub mipLevel: i32,
            pub depthSlice: i32,
        }
    }
}
