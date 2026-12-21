use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+LogLevel")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "LogLevel")]
    enum LogLevel: i32 {
        All = 255i32,
        Default = 3i32,
        Error = 1i32,
        Info = 4i32,
        None = 0i32,
        Warning = 2i32,
    }
}
