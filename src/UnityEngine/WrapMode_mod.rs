use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+WrapMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "WrapMode")]
    enum WrapMode: i32 {
        Default = 0i32,
        Clamp = 1i32,
        Loop = 2i32,
        PingPong = 4i32,
        ClampForever = 8i32,
        ;
        Once = Clamp,
    }
}
