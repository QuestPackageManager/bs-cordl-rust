use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+AsyncCausalityStatus")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "AsyncCausalityStatus")]
    enum AsyncCausalityStatus: i32 {
        Canceled = 2i32,
        Completed = 1i32,
        Error = 3i32,
        Started = 0i32,
    }
}
