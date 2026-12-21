use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+PInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "PInfo")]
    enum PInfo: i32 {
        Attributes = 1i32,
        DeclaringType = 16i32,
        GetMethod = 2i32,
        Name = 32i32,
        ReflectedType = 8i32,
        SetMethod = 4i32,
    }
}
