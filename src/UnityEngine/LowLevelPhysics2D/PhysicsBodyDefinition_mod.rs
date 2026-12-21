use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsBodyDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsBodyDefinition", feature = "UnityEngine+LowLevelPhysics2D+PhysicsBodyDefinition")]
    struct PhysicsBodyDefinition {
        fields {
            pub m_BodyType: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyType,
            pub m_BodyConstraints: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyConstraints,
            pub m_TransformWriteMode: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteMode,
            pub m_Position: crate::UnityEngine::Vector2,
            pub m_Rotation: crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate,
            pub m_LinearVelocity: crate::UnityEngine::Vector2,
            pub m_AngularVelocity: f32,
            pub m_LinearDamping: f32,
            pub m_AngularDamping: f32,
            pub m_GravityScale: f32,
            pub m_SleepThreshold: f32,
            pub m_CollisionThreshold: f32,
            pub m_FastCollisionsAllowed: bool,
            pub m_FastRotationAllowed: bool,
            pub m_SleepingAllowed: bool,
            pub m_Awake: bool,
            pub m_Enabled: bool,
        }
        methods {
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(useSettings: bool) = ".ctor";
            static fn get_defaultDefinition() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsBodyDefinition;
        }
    }
}
