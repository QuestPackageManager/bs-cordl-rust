use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+TraceOptions")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "TraceOptions")]
    enum TraceOptions: i32 {
        Callstack = 32i32,
        DateTime = 2i32,
        LogicalOperationStack = 1i32,
        None = 0i32,
        ProcessId = 8i32,
        ThreadId = 16i32,
        Timestamp = 4i32,
    }
}
