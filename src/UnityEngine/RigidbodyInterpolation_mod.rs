use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RigidbodyInterpolation")]
cordl_type! {
    #[il2cpp("UnityEngine", "RigidbodyInterpolation")]
    enum RigidbodyInterpolation: i32 {
        Extrapolate = 2i32,
        Interpolate = 1i32,
        None = 0i32,
    }
}
