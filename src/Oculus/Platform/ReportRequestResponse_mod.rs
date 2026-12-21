use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+ReportRequestResponse")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "ReportRequestResponse")]
    enum ReportRequestResponse: i32 {
        Handled = 1i32,
        Unavailable = 3i32,
        Unhandled = 2i32,
        Unknown = 0i32,
    }
}
