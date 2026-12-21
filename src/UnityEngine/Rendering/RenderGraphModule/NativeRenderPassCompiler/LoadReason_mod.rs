use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+LoadReason"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "LoadReason")]
    enum LoadReason: i32 {
        ClearCreated = 4i32,
        ClearImported = 3i32,
        Count = 6i32,
        FullyRewritten = 5i32,
        InvalidReason = 0i32,
        LoadImported = 1i32,
        LoadPreviouslyWritten = 2i32,
    }
}
