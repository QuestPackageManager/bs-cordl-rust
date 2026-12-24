use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SphereCuttableBySaber")]
cordl_type! {
    #[il2cpp("", "SphereCuttableBySaber", feature = "SphereCuttableBySaber")]
    class SphereCuttableBySaber: crate::GlobalNamespace::CuttableBySaber, marker = UnityObject {
        fields {
            pub _collider: __il::Gc<crate::UnityEngine::SphereCollider>,
            pub _canBeCut: bool,
        }
        methods {
            inst fn Awake();
            virtual(7) fn Cut(saber: __il::Gc<crate::GlobalNamespace::Saber>, cutPoint: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, cutDirVec: crate::UnityEngine::Vector3);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_canBeCut() -> bool;
            virtual(6) fn get_radius() -> f32;
            virtual(5) fn set_canBeCut(value: bool);
        }
    }
}
