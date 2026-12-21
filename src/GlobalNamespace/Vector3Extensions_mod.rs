use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Vector3Extensions")]
cordl_type! {
    #[il2cpp("", "Vector3Extensions", feature = "Vector3Extensions")]
    class Vector3Extensions: __il::Il2CppObject {
        methods {
            static fn Abs(vector: __il::ByRef<crate::UnityEngine::Vector3>) -> crate::UnityEngine::Vector3;
            static fn InverseLerp(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3, value: crate::UnityEngine::Vector3) -> f32;
            static fn MirrorEulerAnglesOnYZPlane(vector: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn MirrorOnYZPlane(vector: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn RotatedAroundPivot(vector: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, pivot: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
        }
    }
}
