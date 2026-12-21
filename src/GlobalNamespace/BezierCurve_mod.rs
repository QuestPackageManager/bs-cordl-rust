use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BezierCurve")]
cordl_type! {
    #[il2cpp("", "BezierCurve", feature = "BezierCurve")]
    struct BezierCurve {
        fields {
            pub p0: crate::UnityEngine::Vector3,
            pub p1: crate::UnityEngine::Vector3,
            pub p2: crate::UnityEngine::Vector3,
            pub p3: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn _ctor(p0: crate::UnityEngine::Vector3, p1: crate::UnityEngine::Vector3, p2: crate::UnityEngine::Vector3, p3: crate::UnityEngine::Vector3) = ".ctor";
        }
    }
}
