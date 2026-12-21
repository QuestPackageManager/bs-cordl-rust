use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+EventLogEntryType")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "EventLogEntryType")]
    enum EventLogEntryType: i32 {
        Error = 1i32,
        FailureAudit = 16i32,
        Information = 4i32,
        SuccessAudit = 8i32,
        Warning = 2i32,
    }
}
