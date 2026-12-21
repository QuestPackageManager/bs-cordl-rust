use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SendMessageOptions")]
cordl_type! {
    #[il2cpp("UnityEngine", "SendMessageOptions")]
    enum SendMessageOptions: i32 {
        DontRequireReceiver = 1i32,
        RequireReceiver = 0i32,
    }
}
