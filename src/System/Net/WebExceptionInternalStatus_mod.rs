use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebExceptionInternalStatus")]
cordl_type! {
    #[il2cpp("System.Net", "WebExceptionInternalStatus")]
    enum WebExceptionInternalStatus: i32 {
        Isolated = 3i32,
        Recoverable = 2i32,
        RequestFatal = 0i32,
        ServicePointFatal = 1i32,
    }
}
