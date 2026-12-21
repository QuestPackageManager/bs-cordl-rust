use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+ExceptionHandlingClauseOptions")]
cordl_type! {
    #[il2cpp("System.Reflection", "ExceptionHandlingClauseOptions")]
    enum ExceptionHandlingClauseOptions: i32 {
        Clause = 0i32,
        Fault = 4i32,
        Filter = 1i32,
        Finally = 2i32,
    }
}
