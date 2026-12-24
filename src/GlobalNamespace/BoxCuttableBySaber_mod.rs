use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BoxCuttableBySaber")]
cordl_type! {
    #[il2cpp("", "BoxCuttableBySaber", feature = "BoxCuttableBySaber")]
    class BoxCuttableBySaber: crate::GlobalNamespace::CuttableBySaber, marker = UnityObject {
        fields {
            pub _collider: __il::Gc<crate::UnityEngine::BoxCollider>,
            pub _canBeCut: bool,
            pub _radius: f32,
        }
        methods {
            inst fn Awake();
            virtual(7) fn Cut(saber: __il::Gc<crate::GlobalNamespace::Saber>, cutPoint: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, cutDirVec: crate::UnityEngine::Vector3);
            ctor fn New();
            inst fn RefreshRadius();
            inst fn SetColliderCenterAndSize(center: crate::UnityEngine::Vector3, _cordl_size: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_canBeCut() -> bool;
            inst fn get_colliderCenter() -> crate::UnityEngine::Vector3;
            inst fn get_colliderSize() -> crate::UnityEngine::Vector3;
            virtual(6) fn get_radius() -> f32;
            virtual(5) fn set_canBeCut(value: bool);
            inst fn set_colliderCenter(value: crate::UnityEngine::Vector3);
            inst fn set_colliderSize(value: crate::UnityEngine::Vector3);
        }
    }
}
