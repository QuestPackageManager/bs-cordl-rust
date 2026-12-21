use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+AsyncOperationStatus")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "AsyncOperationStatus")]
    enum AsyncOperationStatus: i32 {
        Failed = 2i32,
        None = 0i32,
        Succeeded = 1i32,
    }
}
