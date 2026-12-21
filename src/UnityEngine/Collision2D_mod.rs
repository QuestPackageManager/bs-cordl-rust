use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Collision2D")]
cordl_type! {
    #[il2cpp("UnityEngine", "Collision2D", feature = "UnityEngine+Collision2D")]
    class Collision2D: __il::Il2CppObject {
        fields {
            pub m_Collider: i32,
            pub m_OtherCollider: i32,
            pub m_Rigidbody: i32,
            pub m_OtherRigidbody: i32,
            pub m_RelativeVelocity: crate::UnityEngine::Vector2,
            pub m_Enabled: i32,
            pub m_ContactCount: i32,
            pub m_ReusedContacts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ContactPoint2D>>,
            pub m_LegacyContacts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ContactPoint2D>>,
        }
    }
}
