use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PenEventType")]
cordl_type! {
    #[il2cpp("UnityEngine", "PenEventType")]
    enum PenEventType: i32 {
        NoContact = 0i32,
        PenDown = 1i32,
        PenUp = 2i32,
    }
}
