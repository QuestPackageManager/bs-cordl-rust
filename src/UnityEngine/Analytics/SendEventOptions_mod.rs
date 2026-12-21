use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+SendEventOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "SendEventOptions")]
    enum SendEventOptions: i32 {
        kAppendBuildGuid = 1i32,
        kAppendBuildTarget = 2i32,
        kAppendNone = 0i32,
    }
}
