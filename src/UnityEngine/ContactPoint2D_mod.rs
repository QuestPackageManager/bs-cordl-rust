use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ContactPoint2D")]
cordl_type! {
    #[il2cpp("UnityEngine", "ContactPoint2D", feature = "UnityEngine+ContactPoint2D")]
    struct ContactPoint2D {
        fields {
            pub m_Point: crate::UnityEngine::Vector2,
            pub m_Normal: crate::UnityEngine::Vector2,
            pub m_RelativeVelocity: crate::UnityEngine::Vector2,
            pub m_Friction: f32,
            pub m_Bounciness: f32,
            pub m_Separation: f32,
            pub m_NormalImpulse: f32,
            pub m_TangentImpulse: f32,
            pub m_Collider: i32,
            pub m_OtherCollider: i32,
            pub m_Rigidbody: i32,
            pub m_OtherRigidbody: i32,
            pub m_Enabled: i32,
        }
    }
}
