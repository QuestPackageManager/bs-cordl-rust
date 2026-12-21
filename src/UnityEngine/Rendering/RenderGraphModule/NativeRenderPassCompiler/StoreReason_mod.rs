use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+StoreReason"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "StoreReason")]
    enum StoreReason: i32 {
        Count = 7i32,
        DiscardBindMs = 5i32,
        DiscardImported = 3i32,
        DiscardUnused = 4i32,
        InvalidReason = 0i32,
        NoMSAABuffer = 6i32,
        StoreImported = 1i32,
        StoreUsedByLaterPass = 2i32,
    }
}
