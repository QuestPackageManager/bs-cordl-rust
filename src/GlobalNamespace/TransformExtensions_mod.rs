use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TransformExtensions")]
cordl_type! {
    #[il2cpp("", "TransformExtensions", feature = "TransformExtensions")]
    class TransformExtensions: __il::Il2CppObject {
        methods {
            static fn CalculateTransformDepth(transform: __il::Gc<crate::UnityEngine::Transform>) -> i32;
            static fn ExtractGlobalPose(transform: __il::Gc<crate::UnityEngine::Transform>) -> crate::UnityEngine::Pose;
            static fn ExtractLocalPose(transform: __il::Gc<crate::UnityEngine::Transform>) -> crate::UnityEngine::Pose;
            static fn FindChildRecursively(parent: __il::Gc<crate::UnityEngine::Transform>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Transform>;
            static fn InverseTransformRotation(trans: __il::Gc<crate::UnityEngine::Transform>, worldRotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Quaternion;
        }
    }
}
