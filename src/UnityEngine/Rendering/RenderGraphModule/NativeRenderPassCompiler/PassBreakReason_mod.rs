use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassBreakReason"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "PassBreakReason")]
    enum PassBreakReason: i32 {
        AttachmentLimitReached = 5i32,
        Count = 10i32,
        DifferentDepthTextures = 4i32,
        EndOfGraph = 7i32,
        FRStateMismatch = 8i32,
        Merged = 9i32,
        NextPassReadsTexture = 2i32,
        NonRasterPass = 3i32,
        NotOptimized = 0i32,
        SubPassLimitReached = 6i32,
        TargetSizeMismatch = 1i32,
    }
}
