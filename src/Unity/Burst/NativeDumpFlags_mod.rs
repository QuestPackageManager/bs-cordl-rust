use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+NativeDumpFlags")]
cordl_type! {
    #[il2cpp("Unity.Burst", "NativeDumpFlags")]
    enum NativeDumpFlags: i32 {
        All = 1021i32,
        Analysis = 64i32,
        Asm = 16i32,
        Function = 32i32,
        IL = 1i32,
        ILPre = 256i32,
        IR = 4i32,
        IROptimized = 8i32,
        IRPassAnalysis = 128i32,
        IRPerEntryPoint = 512i32,
        None = 0i32,
        Unused = 2i32,
    }
}
