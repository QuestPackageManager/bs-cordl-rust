use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Haptics+Controller")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "Controller")]
    enum Controller: i32 {
        Both = 2i32,
        Left = 0i32,
        Right = 1i32,
    }
}
