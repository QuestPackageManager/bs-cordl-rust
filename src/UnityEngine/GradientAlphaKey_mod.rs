use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GradientAlphaKey")]
cordl_type! {
    #[il2cpp("UnityEngine", "GradientAlphaKey", feature = "UnityEngine+GradientAlphaKey")]
    struct GradientAlphaKey {
        fields {
            pub alpha: f32,
            pub _cordl_time: f32,
        }
        methods {
            inst fn _ctor(alpha: f32, _cordl_time: f32) = ".ctor";
        }
    }
}
