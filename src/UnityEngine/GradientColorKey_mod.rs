use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GradientColorKey")]
cordl_type! {
    #[il2cpp("UnityEngine", "GradientColorKey", feature = "UnityEngine+GradientColorKey")]
    struct GradientColorKey {
        fields {
            pub color: crate::UnityEngine::Color,
            pub _cordl_time: f32,
        }
        methods {
            inst fn _ctor(col: crate::UnityEngine::Color, _cordl_time: f32) = ".ctor";
        }
    }
}
