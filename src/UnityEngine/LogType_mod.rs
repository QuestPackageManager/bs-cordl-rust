use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LogType")]
cordl_type! {
    #[il2cpp("UnityEngine", "LogType")]
    enum LogType: i32 {
        Error = 0i32,
        _cordl_Assert = 1i32 => "Assert",
        Warning = 2i32,
        Log = 3i32,
        Exception = 4i32,
    }
}
