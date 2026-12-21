use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+StaticAccessorType")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "StaticAccessorType")]
    enum StaticAccessorType: i32 {
        Arrow = 1i32,
        ArrowWithDefaultReturnIfNull = 3i32,
        Dot = 0i32,
        DoubleColon = 2i32,
    }
}
