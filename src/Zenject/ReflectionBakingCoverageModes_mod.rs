use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ReflectionBakingCoverageModes")]
cordl_type! {
    #[il2cpp("Zenject", "ReflectionBakingCoverageModes")]
    enum ReflectionBakingCoverageModes: i32 {
        FallbackToDirectReflection = 0i32,
        FallbackToDirectReflectionWithWarning = 2i32,
        NoCheckAssumeFullCoverage = 1i32,
    }
}
