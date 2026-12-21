use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidOrientation")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidOrientation")]
    enum AndroidOrientation: i32 {
        Landscape = 2i32,
        Portrait = 1i32,
        Undefined = 0i32,
    }
}
