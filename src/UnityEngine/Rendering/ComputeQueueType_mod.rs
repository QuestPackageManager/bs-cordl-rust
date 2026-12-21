use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ComputeQueueType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ComputeQueueType")]
    enum ComputeQueueType: i32 {
        Background = 1i32,
        Default = 0i32,
        Urgent = 2i32,
    }
}
