use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+StackCrawlMark")]
cordl_type! {
    #[il2cpp("System.Threading", "StackCrawlMark")]
    enum StackCrawlMark: i32 {
        LookForMe = 0i32,
        LookForMyCaller = 1i32,
        LookForMyCallersCaller = 2i32,
        LookForThread = 3i32,
    }
}
