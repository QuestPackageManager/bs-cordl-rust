use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystemCurveMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystemCurveMode")]
    enum ParticleSystemCurveMode: i32 {
        Constant = 0i32,
        Curve = 1i32,
        TwoConstants = 3i32,
        TwoCurves = 2i32,
    }
}
