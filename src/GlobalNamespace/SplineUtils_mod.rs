use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SplineUtils")]
cordl_type! {
    #[il2cpp("", "SplineUtils", feature = "SplineUtils")]
    class SplineUtils: __il::Il2CppObject {
        methods {
            static fn Interpolate(t0: crate::UnityEngine::Vector3, p0: crate::UnityEngine::Vector3, p1: crate::UnityEngine::Vector3, t1: crate::UnityEngine::Vector3, f: f32) -> crate::UnityEngine::Vector3;
        }
    }
}
