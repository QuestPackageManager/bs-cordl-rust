use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ContactPoint")]
cordl_type! {
    #[il2cpp("UnityEngine", "ContactPoint", feature = "UnityEngine+ContactPoint")]
    struct ContactPoint {
        fields {
            pub m_Point: crate::UnityEngine::Vector3,
            pub m_Normal: crate::UnityEngine::Vector3,
            pub m_Impulse: crate::UnityEngine::Vector3,
            pub m_ThisColliderEntityId: crate::UnityEngine::EntityId,
            pub m_OtherColliderEntityId: crate::UnityEngine::EntityId,
            pub m_Separation: f32,
        }
        methods {
            inst fn _ctor(point: crate::UnityEngine::Vector3, normal: crate::UnityEngine::Vector3, impulse: crate::UnityEngine::Vector3, separation: f32, thisEntityId: crate::UnityEngine::EntityId, otherEntityId: crate::UnityEngine::EntityId) = ".ctor";
            inst fn get_impulse() -> crate::UnityEngine::Vector3;
            inst fn get_normal() -> crate::UnityEngine::Vector3;
            inst fn get_otherCollider() -> __il::Gc<crate::UnityEngine::Collider>;
            inst fn get_point() -> crate::UnityEngine::Vector3;
            inst fn get_separation() -> f32;
            inst fn get_thisCollider() -> __il::Gc<crate::UnityEngine::Collider>;
        }
    }
}
