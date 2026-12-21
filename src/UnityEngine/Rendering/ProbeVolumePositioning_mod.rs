use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumePositioning")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumePositioning", feature = "UnityEngine+Rendering+ProbeVolumePositioning")]
    class ProbeVolumePositioning: __il::Il2CppObject {
        methods {
            static fn OBBAABBIntersect(a: __il::ByRef<crate::UnityEngine::Rendering::ProbeReferenceVolume_Volume>, b: __il::ByRef<crate::UnityEngine::Bounds>, aAABB: __il::ByRef<crate::UnityEngine::Bounds>) -> bool;
            static fn OBBContains(obb: __il::ByRef<crate::UnityEngine::Rendering::ProbeReferenceVolume_Volume>, point: crate::UnityEngine::Vector3) -> bool;
            static fn OBBIntersect(a: __il::ByRef<crate::UnityEngine::Rendering::ProbeReferenceVolume_Volume>, b: __il::ByRef<crate::UnityEngine::Rendering::ProbeReferenceVolume_Volume>) -> bool;
            static fn ProjectAABB(corners: __il::ByRef<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>>, axis: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector2;
            static fn ProjectOBB(a: __il::ByRef<crate::UnityEngine::Rendering::ProbeReferenceVolume_Volume>, axis: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector2;
        }
    }
}
