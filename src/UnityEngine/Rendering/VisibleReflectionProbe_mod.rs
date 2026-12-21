use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VisibleReflectionProbe")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VisibleReflectionProbe", feature = "UnityEngine+Rendering+VisibleReflectionProbe")]
    struct VisibleReflectionProbe {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::VisibleReflectionProbe>,
        }
        fields {
            pub m_Bounds: crate::UnityEngine::Bounds,
            pub m_LocalToWorldMatrix: crate::UnityEngine::Matrix4x4,
            pub m_HdrData: crate::UnityEngine::Vector4,
            pub m_Center: crate::UnityEngine::Vector3,
            pub m_BlendDistance: f32,
            pub m_Importance: i32,
            pub m_BoxProjection: i32,
            pub m_InstanceId: i32,
            pub m_TextureId: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_VisibleReflectionProbe0(other: crate::UnityEngine::Rendering::VisibleReflectionProbe) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_blendDistance() -> f32;
            inst fn get_bounds() -> crate::UnityEngine::Bounds;
            inst fn get_hdrData() -> crate::UnityEngine::Vector4;
            inst fn get_importance() -> i32;
            inst fn get_isBoxProjection() -> bool;
            inst fn get_localToWorldMatrix() -> crate::UnityEngine::Matrix4x4;
            inst fn get_reflectionProbe() -> __il::Gc<crate::UnityEngine::ReflectionProbe>;
            inst fn get_texture() -> __il::Gc<crate::UnityEngine::Texture>;
        }
    }
}
