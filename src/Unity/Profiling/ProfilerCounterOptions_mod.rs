use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerCounterOptions")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerCounterOptions")]
    enum ProfilerCounterOptions: u16 {
        FlushOnEndOfFrame = 2u16,
        None = 0u16,
        ResetToZeroOnFlush = 4u16,
    }
}
