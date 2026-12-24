use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ContactPairHeader")]
cordl_type! {
    #[il2cpp("UnityEngine", "ContactPairHeader", feature = "UnityEngine+ContactPairHeader")]
    struct ContactPairHeader {
        fields {
            pub m_BodyID: crate::UnityEngine::EntityId,
            pub m_OtherBodyID: crate::UnityEngine::EntityId,
            pub m_StartPtr: crate::System::IntPtr,
            pub m_NbPairs: u32,
            pub m_Flags: crate::UnityEngine::CollisionPairHeaderFlags,
            pub m_ThisBodyLinearVelocity: crate::UnityEngine::Vector3,
            pub m_ThisBodyAngularVelocity: crate::UnityEngine::Vector3,
            pub m_OtherBodyLinearVelocity: crate::UnityEngine::Vector3,
            pub m_OtherBodyAngularVelocity: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn GetContactPair(index: i32) -> crate::UnityEngine::ContactPair as __il::ByRefMut<crate::UnityEngine::ContactPair>;
            inst fn GetContactPair_Internal(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Body() -> __il::Gc<crate::UnityEngine::Component>;
            inst fn get_BodyInstanceID() -> i32;
            inst fn get_OtherBody() -> __il::Gc<crate::UnityEngine::Component>;
            inst fn get_OtherBodyInstanceID() -> i32;
            inst fn get_PairCount() -> i32;
            inst fn get_body() -> __il::Gc<crate::UnityEngine::Component>;
            inst fn get_bodyAngularVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_bodyEntityId() -> crate::UnityEngine::EntityId;
            inst fn get_bodyInstanceID() -> i32;
            inst fn get_bodyLinearVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_hasRemovedBody() -> bool;
            inst fn get_otherBody() -> __il::Gc<crate::UnityEngine::Component>;
            inst fn get_otherBodyAngularVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_otherBodyEntityId() -> crate::UnityEngine::EntityId;
            inst fn get_otherBodyInstanceID() -> i32;
            inst fn get_otherBodyLinearVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_pairCount() -> i32;
        }
    }
}
