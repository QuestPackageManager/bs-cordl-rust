use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+LogOutput")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "LogOutput")]
    enum LogOutput: i32 {
        Console = 1i32,
        File = 2i32,
        None = 0i32,
    }
}
