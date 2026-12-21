use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ThreadPriority")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadPriority")]
    enum ThreadPriority: i32 {
        AboveNormal = 3i32,
        BelowNormal = 1i32,
        Highest = 4i32,
        Lowest = 0i32,
        Normal = 2i32,
    }
}
