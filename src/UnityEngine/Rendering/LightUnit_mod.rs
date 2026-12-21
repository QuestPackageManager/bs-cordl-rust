use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LightUnit")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LightUnit")]
    enum LightUnit: i32 {
        Candela = 1i32,
        Ev100 = 4i32,
        Lumen = 0i32,
        Lux = 2i32,
        Nits = 3i32,
    }
}
