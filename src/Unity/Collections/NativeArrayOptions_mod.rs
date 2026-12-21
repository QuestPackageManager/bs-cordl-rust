use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeArrayOptions")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeArrayOptions")]
    enum NativeArrayOptions: i32 {
        ClearMemory = 1i32,
        UninitializedMemory = 0i32,
    }
}
