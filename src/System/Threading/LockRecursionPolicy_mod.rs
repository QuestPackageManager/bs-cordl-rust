use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+LockRecursionPolicy")]
cordl_type! {
    #[il2cpp("System.Threading", "LockRecursionPolicy")]
    enum LockRecursionPolicy: i32 {
        NoRecursion = 0i32,
        SupportsRecursion = 1i32,
    }
}
