use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+AsyncOperationStatus")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "AsyncOperationStatus")]
    enum AsyncOperationStatus: i32 {
        Complete = 3i32,
        Continue = 1i32,
        Initialize = 0i32,
        ReadDone = 2i32,
    }
}
