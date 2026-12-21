use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ControllerColliderHit")]
cordl_type! {
    #[il2cpp("UnityEngine", "ControllerColliderHit", feature = "UnityEngine+ControllerColliderHit")]
    class ControllerColliderHit: __il::Il2CppObject {
        fields {
            pub m_Controller: __il::Gc<crate::UnityEngine::CharacterController>,
            pub m_Collider: __il::Gc<crate::UnityEngine::Collider>,
            pub m_Point: crate::UnityEngine::Vector3,
            pub m_Normal: crate::UnityEngine::Vector3,
            pub m_MoveDirection: crate::UnityEngine::Vector3,
            pub m_MoveLength: f32,
            pub m_Push: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_collider() -> __il::Gc<crate::UnityEngine::Collider>;
            inst fn get_controller() -> __il::Gc<crate::UnityEngine::CharacterController>;
            inst fn get_gameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_moveDirection() -> crate::UnityEngine::Vector3;
            inst fn get_moveLength() -> f32;
            inst fn get_normal() -> crate::UnityEngine::Vector3;
            inst fn get_point() -> crate::UnityEngine::Vector3;
            inst fn get_push() -> bool;
            inst fn get_rigidbody() -> __il::Gc<crate::UnityEngine::Rigidbody>;
            inst fn get_transform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn set_push(value: bool);
        }
    }
}
