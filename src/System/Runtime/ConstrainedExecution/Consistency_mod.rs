use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+ConstrainedExecution+Consistency")]
cordl_type! {
    #[il2cpp("System.Runtime.ConstrainedExecution", "Consistency")]
    enum Consistency: i32 {
        MayCorruptAppDomain = 1i32,
        MayCorruptInstance = 2i32,
        MayCorruptProcess = 0i32,
        WillNotCorruptState = 3i32,
    }
}
