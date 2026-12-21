use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsMath")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsMath", feature = "UnityEngine+LowLevelPhysics2D+PhysicsMath")]
    struct PhysicsMath, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn AngularVelocityToQuaternion(angularVelocity: f32, deltaTime: f32, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane) -> crate::UnityEngine::Quaternion;
            static fn Atan2(y: f32, x: f32) -> f32;
            static fn Swizzle(position: crate::UnityEngine::Vector3, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane) -> crate::UnityEngine::Vector3;
            static fn ToPosition3D(position: crate::UnityEngine::Vector2, reference: crate::UnityEngine::Vector3, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane) -> crate::UnityEngine::Vector3;
            static fn ToRotation2D(quaternion: crate::UnityEngine::Quaternion, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane) -> f32;
            static fn ToRotationFast3D(angle: f32, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane) -> crate::UnityEngine::Quaternion;
            static fn ToRotationSlow3D(angle: f32, reference: crate::UnityEngine::Quaternion, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane) -> crate::UnityEngine::Quaternion;
        }
    }
}
