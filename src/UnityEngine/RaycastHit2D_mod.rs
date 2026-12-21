use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RaycastHit2D")]
cordl_type! {
    #[il2cpp("UnityEngine", "RaycastHit2D", feature = "UnityEngine+RaycastHit2D")]
    struct RaycastHit2D {
        fields {
            pub m_Centroid: crate::UnityEngine::Vector2,
            pub m_Point: crate::UnityEngine::Vector2,
            pub m_Normal: crate::UnityEngine::Vector2,
            pub m_Distance: f32,
            pub m_Fraction: f32,
            pub m_Collider: crate::UnityEngine::EntityId,
        }
        methods {
            inst fn get_collider() -> __il::Gc<crate::UnityEngine::Collider2D>;
            inst fn get_distance() -> f32;
            inst fn get_fraction() -> f32;
            inst fn get_normal() -> crate::UnityEngine::Vector2;
            inst fn get_point() -> crate::UnityEngine::Vector2;
        }
    }
}
