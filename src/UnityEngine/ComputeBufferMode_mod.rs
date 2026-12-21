use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ComputeBufferMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "ComputeBufferMode")]
    enum ComputeBufferMode: i32 {
        Circular = 2i32,
        Dynamic = 1i32,
        Immutable = 0i32,
        StreamOut = 3i32,
        SubUpdates = 4i32,
    }
}
