use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PointerType")]
cordl_type! {
    #[il2cpp("UnityEngine", "PointerType")]
    enum PointerType: i32 {
        Mouse = 0i32,
        Pen = 2i32,
        Touch = 1i32,
    }
}
