use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PenStatus")]
cordl_type! {
    #[il2cpp("UnityEngine", "PenStatus")]
    enum PenStatus: i32 {
        Barrel = 2i32,
        Contact = 1i32,
        Eraser = 8i32,
        Inverted = 4i32,
        None = 0i32,
    }
}
