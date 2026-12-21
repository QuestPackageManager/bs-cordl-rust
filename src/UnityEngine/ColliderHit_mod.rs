use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ColliderHit")]
cordl_type! {
    #[il2cpp("UnityEngine", "ColliderHit", feature = "UnityEngine+ColliderHit")]
    struct ColliderHit {
        fields {
            pub m_ColliderInstanceID: i32,
        }
        methods {
            inst fn get_collider() -> __il::Gc<crate::UnityEngine::Collider>;
            inst fn get_instanceID() -> i32;
        }
    }
}
