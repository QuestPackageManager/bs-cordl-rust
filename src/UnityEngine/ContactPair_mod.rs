use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ContactPair")]
cordl_type! {
    #[il2cpp("UnityEngine", "ContactPair", feature = "UnityEngine+ContactPair")]
    struct ContactPair {
        fields {
            pub m_ColliderID: crate::UnityEngine::EntityId,
            pub m_OtherColliderID: crate::UnityEngine::EntityId,
            pub m_StartPtr: crate::System::IntPtr,
            pub m_NbPoints: u32,
            pub m_Flags: crate::UnityEngine::CollisionPairFlags,
            pub m_Events: crate::UnityEngine::CollisionPairEventFlags,
            pub m_ImpulseSum: crate::UnityEngine::Vector3,
        }
        consts {
            c_InvalidFaceIndex: u32 = 4294967295u32;
        }
        methods {
            inst fn CopyToNativeArray(buffer: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ContactPairPoint>);
            inst fn ExtractContacts(managedContainer: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ContactPoint>>, flipped: bool) -> i32;
            inst fn ExtractContactsArray(managedContainer: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ContactPoint>>, flipped: bool) -> i32;
            inst fn GetContactPoint(index: i32) -> crate::UnityEngine::ContactPairPoint as __il::ByRefMut<crate::UnityEngine::ContactPairPoint>;
            inst fn GetContactPointFaceIndex(contactIndex: i32) -> u32;
            inst fn GetContactPoint_Internal(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Collider() -> __il::Gc<crate::UnityEngine::Collider>;
            inst fn get_ColliderInstanceID() -> i32;
            inst fn get_ContactCount() -> i32;
            inst fn get_ImpulseSum() -> crate::UnityEngine::Vector3;
            inst fn get_IsCollisionEnter() -> bool;
            inst fn get_IsCollisionExit() -> bool;
            inst fn get_IsCollisionStay() -> bool;
            inst fn get_OtherCollider() -> __il::Gc<crate::UnityEngine::Collider>;
            inst fn get_OtherColliderInstanceID() -> i32;
            inst fn get_collider() -> __il::Gc<crate::UnityEngine::Collider>;
            inst fn get_colliderEntityId() -> crate::UnityEngine::EntityId;
            inst fn get_colliderInstanceID() -> i32;
            inst fn get_contactCount() -> i32;
            inst fn get_hasRemovedCollider() -> bool;
            inst fn get_impulseSum() -> crate::UnityEngine::Vector3;
            inst fn get_isCollisionEnter() -> bool;
            inst fn get_isCollisionExit() -> bool;
            inst fn get_isCollisionStay() -> bool;
            inst fn get_otherCollider() -> __il::Gc<crate::UnityEngine::Collider>;
            inst fn get_otherColliderEntityId() -> crate::UnityEngine::EntityId;
            inst fn get_otherColliderInstanceID() -> i32;
        }
    }
}
