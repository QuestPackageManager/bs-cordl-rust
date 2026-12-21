use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+LazyThreadSafetyMode")]
cordl_type! {
    #[il2cpp("System.Threading", "LazyThreadSafetyMode")]
    enum LazyThreadSafetyMode: i32 {
        ExecutionAndPublication = 2i32,
        None = 0i32,
        PublicationOnly = 1i32,
    }
}
