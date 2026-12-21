use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioRolloffMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioRolloffMode")]
    enum AudioRolloffMode: i32 {
        Custom = 2i32,
        Linear = 1i32,
        Logarithmic = 0i32,
    }
}
