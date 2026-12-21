use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+U2D+SpriteBone")]
cordl_type! {
    #[il2cpp("UnityEngine.U2D", "SpriteBone", feature = "UnityEngine+U2D+SpriteBone")]
    struct SpriteBone {
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Guid: __il::Gc<__il::Il2CppString>,
            pub m_Position: crate::UnityEngine::Vector3,
            pub m_Rotation: crate::UnityEngine::Quaternion,
            pub m_Length: f32,
            pub m_ParentId: i32,
            pub m_Color: crate::UnityEngine::Color32,
        }
    }
}
