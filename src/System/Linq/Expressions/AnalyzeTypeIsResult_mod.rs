use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+AnalyzeTypeIsResult")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "AnalyzeTypeIsResult")]
    enum AnalyzeTypeIsResult: i32 {
        KnownAssignable = 2i32,
        KnownFalse = 0i32,
        KnownTrue = 1i32,
        Unknown = 3i32,
    }
}
