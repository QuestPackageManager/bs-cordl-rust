use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Collision")]
cordl_type! {
    #[il2cpp("UnityEngine", "Collision", feature = "UnityEngine+Collision")]
    class Collision: __il::Il2CppObject {
        fields {
            pub m_Header: crate::UnityEngine::ContactPairHeader,
            pub m_Pair: crate::UnityEngine::ContactPair,
            pub m_Flipped: bool,
            pub m_LegacyContacts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ContactPoint>>,
        }
        methods {
            inst fn GetContact(index: i32) -> crate::UnityEngine::ContactPoint;
            inst fn GetContacts_Il2CppArray0(contacts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ContactPoint>>) -> i32 = "GetContacts";
            inst fn GetContacts_List_1_1(contacts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ContactPoint>>) -> i32 = "GetContacts";
            ctor fn New_0();
            ctor fn New_ByRef_ByRef__cordl_bool1(header: __il::ByRef<crate::UnityEngine::ContactPairHeader>, pair: __il::ByRef<crate::UnityEngine::ContactPair>, flipped: bool);
            inst fn Reuse(header: __il::ByRef<crate::UnityEngine::ContactPairHeader>, pair: __il::ByRef<crate::UnityEngine::ContactPair>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ByRef_ByRef__cordl_bool1(header: __il::ByRef<crate::UnityEngine::ContactPairHeader>, pair: __il::ByRef<crate::UnityEngine::ContactPair>, flipped: bool) = ".ctor";
            inst fn get_Flipped() -> bool;
            inst fn get_angularVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_articulationBody() -> __il::Gc<crate::UnityEngine::ArticulationBody>;
            inst fn get_body() -> __il::Gc<crate::UnityEngine::Component>;
            inst fn get_collider() -> __il::Gc<crate::UnityEngine::Collider>;
            inst fn get_contactCount() -> i32;
            inst fn get_contacts() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::ContactPoint>>;
            inst fn get_gameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_impulse() -> crate::UnityEngine::Vector3;
            inst fn get_linearVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_relativeVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_rigidbody() -> __il::Gc<crate::UnityEngine::Rigidbody>;
            inst fn get_thisAngularVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_thisArticulationBody() -> __il::Gc<crate::UnityEngine::ArticulationBody>;
            inst fn get_thisBody() -> __il::Gc<crate::UnityEngine::Component>;
            inst fn get_thisCollider() -> __il::Gc<crate::UnityEngine::Collider>;
            inst fn get_thisGameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_thisLinearVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_thisRigidbody() -> __il::Gc<crate::UnityEngine::Rigidbody>;
            inst fn get_thisTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_transform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn set_Flipped(value: bool);
        }
    }
}
