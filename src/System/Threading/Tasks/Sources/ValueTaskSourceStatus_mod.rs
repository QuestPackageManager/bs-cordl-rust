use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+Sources+ValueTaskSourceStatus")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks.Sources", "ValueTaskSourceStatus")]
    enum ValueTaskSourceStatus: i32 {
        Canceled = 3i32,
        Faulted = 2i32,
        Pending = 0i32,
        Succeeded = 1i32,
    }
}
