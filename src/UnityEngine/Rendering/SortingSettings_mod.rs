use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SortingSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SortingSettings", feature = "UnityEngine+Rendering+SortingSettings")]
    struct SortingSettings {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::SortingSettings>,
        }
        fields {
            pub m_WorldToCameraMatrix: crate::UnityEngine::Matrix4x4,
            pub m_CameraPosition: crate::UnityEngine::Vector3,
            pub m_CustomAxis: crate::UnityEngine::Vector3,
            pub m_Criteria: crate::UnityEngine::Rendering::SortingCriteria,
            pub m_DistanceMetric: crate::UnityEngine::Rendering::DistanceMetric,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SortingSettings0(other: crate::UnityEngine::Rendering::SortingSettings) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(camera: __il::Gc<crate::UnityEngine::Camera>) = ".ctor";
            inst fn get_criteria() -> crate::UnityEngine::Rendering::SortingCriteria;
            inst fn set_criteria(value: crate::UnityEngine::Rendering::SortingCriteria);
        }
    }
}
