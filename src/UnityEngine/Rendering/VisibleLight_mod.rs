use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VisibleLight")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VisibleLight", feature = "UnityEngine+Rendering+VisibleLight")]
    struct VisibleLight {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::VisibleLight>,
        }
        fields {
            pub m_LightType: crate::UnityEngine::LightType,
            pub m_FinalColor: crate::UnityEngine::Color,
            pub m_ScreenRect: crate::UnityEngine::Rect,
            pub m_LocalToWorldMatrix: crate::UnityEngine::Matrix4x4,
            pub m_Range: f32,
            pub m_SpotAngle: f32,
            pub m_InnerSpotAngle: f32,
            pub m_AreaSize: crate::UnityEngine::Vector2,
            pub m_InstanceId: i32,
            pub m_Flags: crate::UnityEngine::Rendering::VisibleLightFlags,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_VisibleLight0(other: crate::UnityEngine::Rendering::VisibleLight) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_finalColor() -> crate::UnityEngine::Color;
            inst fn get_light() -> __il::Gc<crate::UnityEngine::Light>;
            inst fn get_lightType() -> crate::UnityEngine::LightType;
            inst fn get_localToWorldMatrix() -> crate::UnityEngine::Matrix4x4;
            inst fn get_range() -> f32;
            inst fn get_spotAngle() -> f32;
        }
    }
}
