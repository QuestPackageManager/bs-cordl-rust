use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsDistanceJointDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsDistanceJointDefinition", feature = "UnityEngine+LowLevelPhysics2D+PhysicsDistanceJointDefinition")]
    struct PhysicsDistanceJointDefinition {
        fields {
            pub m_BodyA: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
            pub m_BodyB: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
            pub m_LocalAnchorA: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
            pub m_LocalAnchorB: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
            pub m_Distance: f32,
            pub m_EnableSpring: bool,
            pub m_SpringFrequency: f32,
            pub m_SpringDamping: f32,
            pub m_SpringLowerForce: f32,
            pub m_SpringUpperForce: f32,
            pub m_EnableMotor: bool,
            pub m_MotorSpeed: f32,
            pub m_MaxMotorForce: f32,
            pub m_EnableLimit: bool,
            pub m_MinDistanceLimit: f32,
            pub m_MaxDistanceLimit: f32,
            pub m_ForceThreshold: f32,
            pub m_TorqueThreshold: f32,
            pub m_TuningFrequency: f32,
            pub m_TuningDamping: f32,
            pub m_DrawScale: f32,
            pub m_CollideConnected: bool,
        }
        methods {
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(useSettings: bool) = ".ctor";
            static fn get_defaultDefinition() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition;
        }
    }
}
