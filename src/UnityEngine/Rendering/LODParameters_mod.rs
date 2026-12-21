use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODParameters", feature = "UnityEngine+Rendering+LODParameters")]
    struct LODParameters {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::LODParameters>,
        }
        fields {
            pub m_IsOrthographic: i32,
            pub m_CameraPosition: crate::UnityEngine::Vector3,
            pub m_FieldOfView: f32,
            pub m_OrthoSize: f32,
            pub m_CameraPixelHeight: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_LODParameters0(other: crate::UnityEngine::Rendering::LODParameters) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_cameraPixelHeight() -> i32;
            inst fn get_cameraPosition() -> crate::UnityEngine::Vector3;
            inst fn get_fieldOfView() -> f32;
            inst fn get_isOrthographic() -> bool;
            inst fn get_orthoSize() -> f32;
        }
    }
}
