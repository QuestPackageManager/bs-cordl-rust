use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassMergeState"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "PassMergeState")]
    enum PassMergeState: i32 {
        Begin = 0i32,
        End = 2i32,
        None = -1i32,
        SubPass = 1i32,
    }
}
