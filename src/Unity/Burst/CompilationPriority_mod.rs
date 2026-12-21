use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+CompilationPriority")]
cordl_type! {
    #[il2cpp("Unity.Burst", "CompilationPriority")]
    enum CompilationPriority: i32 {
        Asynchronous = 1i32,
        EagerCompilationAsynchronous = 3i32,
        EagerCompilationSynchronous = 0i32,
        ILPP = 2i32,
    }
}
