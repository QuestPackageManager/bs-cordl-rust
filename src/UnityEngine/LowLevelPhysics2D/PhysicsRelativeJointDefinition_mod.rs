use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsRelativeJointDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsRelativeJointDefinition", feature = "UnityEngine+LowLevelPhysics2D+PhysicsRelativeJointDefinition")]
    struct PhysicsRelativeJointDefinition {
        fields {
            pub m_BodyA: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
            pub m_BodyB: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
            pub m_LocalAnchorA: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
            pub m_LocalAnchorB: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
            pub m_LinearVelocity: crate::UnityEngine::Vector2,
            pub m_AngularVelocity: f32,
            pub m_MaxForce: f32,
            pub m_MaxTorque: f32,
            pub m_SpringLinearFrequency: f32,
            pub m_SpringAngularFrequency: f32,
            pub m_SpringLinearDamping: f32,
            pub m_SpringAngularDamping: f32,
            pub m_SpringMaxForce: f32,
            pub m_SpringMaxTorque: f32,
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
            static fn get_defaultDefinition() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsRelativeJointDefinition;
        }
    }
}
