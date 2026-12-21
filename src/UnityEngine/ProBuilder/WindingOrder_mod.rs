use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+WindingOrder")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "WindingOrder")]
    enum WindingOrder: i32 {
        Clockwise = 1i32,
        CounterClockwise = 2i32,
        Unknown = 0i32,
    }
}
