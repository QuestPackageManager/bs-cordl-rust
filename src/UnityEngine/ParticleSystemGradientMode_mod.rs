use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystemGradientMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystemGradientMode")]
    enum ParticleSystemGradientMode: i32 {
        Color = 0i32,
        Gradient = 1i32,
        RandomColor = 4i32,
        TwoColors = 2i32,
        TwoGradients = 3i32,
    }
}
