use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Pose")]
cordl_type! {
    #[il2cpp("UnityEngine", "Pose", feature = "UnityEngine+Pose")]
    struct Pose {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Pose>,
        }
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub rotation: crate::UnityEngine::Quaternion,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Pose1(other: crate::UnityEngine::Pose) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetTransformedBy(lhs: crate::UnityEngine::Pose) -> crate::UnityEngine::Pose;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) = ".ctor";
            inst fn get_forward() -> crate::UnityEngine::Vector3;
            static fn get_identity() -> crate::UnityEngine::Pose;
        }
    }
}
