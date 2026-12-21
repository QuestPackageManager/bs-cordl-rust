use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsFixedJointDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsFixedJointDefinition", feature = "UnityEngine+LowLevelPhysics2D+PhysicsFixedJointDefinition")]
    struct PhysicsFixedJointDefinition {
        fields {
            pub m_BodyA: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
            pub m_BodyB: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
            pub m_LocalAnchorA: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
            pub m_LocalAnchorB: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
            pub m_LinearFrequency: f32,
            pub m_LinearDamping: f32,
            pub m_AngularFrequency: f32,
            pub m_AngularDamping: f32,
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
            static fn get_defaultDefinition() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsFixedJointDefinition;
        }
    }
}
