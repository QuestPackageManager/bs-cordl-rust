use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRCompositionUtil")]
cordl_type! {
    #[il2cpp("", "OVRCompositionUtil", feature = "OVRCompositionUtil")]
    class OVRCompositionUtil: __il::Il2CppObject {
        methods {
            static fn BuildBoundaryMesh(boundaryType: crate::GlobalNamespace::OVRBoundary_BoundaryType, topY: f32, bottomY: f32) -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn GetMaximumBoundaryDistance(camera: __il::Gc<crate::UnityEngine::Camera>, boundaryType: crate::GlobalNamespace::OVRBoundary_BoundaryType) -> f32;
            static fn GetWorldPosition_Camera_Vector3_1(camera: __il::Gc<crate::UnityEngine::Camera>, trackingSpacePosition: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "GetWorldPosition";
            static fn GetWorldPosition_Vector3_0(trackingSpacePosition: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "GetWorldPosition";
            ctor fn New();
            static fn SafeDestroy_ByRefMut1(obj: __il::ByRefMut<__il::Gc<crate::UnityEngine::GameObject>>) = "SafeDestroy";
            static fn SafeDestroy_GameObject0(obj: __il::Gc<crate::UnityEngine::GameObject>) = "SafeDestroy";
            inst fn _ctor() = ".ctor";
        }
    }
}
