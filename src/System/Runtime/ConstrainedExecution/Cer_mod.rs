use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+ConstrainedExecution+Cer")]
cordl_type! {
    #[il2cpp("System.Runtime.ConstrainedExecution", "Cer")]
    enum Cer: i32 {
        MayFail = 1i32,
        None = 0i32,
        Success = 2i32,
    }
}
