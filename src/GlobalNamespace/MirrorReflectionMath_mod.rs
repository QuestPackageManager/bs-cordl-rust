use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirrorReflectionMath")]
cordl_type! {
    #[il2cpp("", "MirrorReflectionMath", feature = "MirrorReflectionMath")]
    class MirrorReflectionMath: __il::Il2CppObject {
        methods {
            static fn CalculateObliqueMatrix(projection: crate::UnityEngine::Matrix4x4, clipPlane: crate::UnityEngine::Vector4) -> crate::UnityEngine::Matrix4x4;
            static fn CalculateReflectionMatrix(plane: crate::UnityEngine::Vector4) -> crate::UnityEngine::Matrix4x4;
            static fn CameraSpacePlane(worldToCameraMatrix: crate::UnityEngine::Matrix4x4, pos: crate::UnityEngine::Vector3, normal: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector4;
            static fn Plane(pos: crate::UnityEngine::Vector3, normal: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector4;
        }
    }
}
