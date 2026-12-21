use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+TraceEventLevel")]
cordl_type! {
    #[il2cpp("System.Runtime", "TraceEventLevel")]
    enum TraceEventLevel: i32 {
        Critical = 1i32,
        Error = 2i32,
        Informational = 4i32,
        LogAlways = 0i32,
        Verbose = 5i32,
        Warning = 3i32,
    }
}
