use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassBreakReason"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "PassBreakReason")]
    enum PassBreakReason: i32 {
        AttachmentLimitReached = 6i32,
        Count = 16i32,
        DifferentDepthTextures = 5i32,
        DifferentShadingRateImages = 10i32,
        DifferentShadingRateStates = 11i32,
        EndOfGraph = 8i32,
        ExtendedFeatureFlagsIncompatible = 13i32,
        FRStateMismatch = 9i32,
        Merged = 15i32,
        MultisampledShaderResolveMustBeLastPass = 12i32,
        NextPassReadsTexture = 2i32,
        NextPassTargetsTexture = 3i32,
        NonRasterPass = 4i32,
        NotOptimized = 0i32,
        PassMergingDisabled = 14i32,
        SubPassLimitReached = 7i32,
        TargetSizeMismatch = 1i32,
    }
}
