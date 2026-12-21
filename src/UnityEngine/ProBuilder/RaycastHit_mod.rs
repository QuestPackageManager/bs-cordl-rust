use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+RaycastHit")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "RaycastHit", feature = "UnityEngine+ProBuilder+RaycastHit")]
    class RaycastHit: __il::Il2CppObject {
        fields {
            pub distance: f32,
            pub point: crate::UnityEngine::Vector3,
            pub normal: crate::UnityEngine::Vector3,
            pub face: i32,
        }
        methods {
            ctor fn New(distance: f32, point: crate::UnityEngine::Vector3, normal: crate::UnityEngine::Vector3, face: i32);
            inst fn _ctor(distance: f32, point: crate::UnityEngine::Vector3, normal: crate::UnityEngine::Vector3, face: i32) = ".ctor";
        }
    }
}
