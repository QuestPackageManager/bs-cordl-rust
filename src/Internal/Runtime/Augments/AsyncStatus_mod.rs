use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Internal+Runtime+Augments+AsyncStatus")]
cordl_type! {
    #[il2cpp("Internal.Runtime.Augments", "AsyncStatus")]
    enum AsyncStatus: i32 {
        Canceled = 2i32,
        Completed = 1i32,
        Error = 3i32,
        Started = 0i32,
    }
}
