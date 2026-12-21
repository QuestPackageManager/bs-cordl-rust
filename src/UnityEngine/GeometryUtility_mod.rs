use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GeometryUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "GeometryUtility", feature = "UnityEngine+GeometryUtility")]
    class GeometryUtility: __il::Il2CppObject {
        methods {
            static fn CalculateFrustumPlanes_Camera0(camera: __il::Gc<crate::UnityEngine::Camera>, planes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>) = "CalculateFrustumPlanes";
            static fn CalculateFrustumPlanes_Matrix4x4_1(worldToProjectionMatrix: crate::UnityEngine::Matrix4x4, planes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>) = "CalculateFrustumPlanes";
            static fn Internal_ExtractPlanes(planes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>, worldToProjectionMatrix: crate::UnityEngine::Matrix4x4);
            static fn Internal_ExtractPlanes_Injected(planes: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>, worldToProjectionMatrix: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            static fn TestPlanesAABB(planes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>, bounds: crate::UnityEngine::Bounds) -> bool;
            static fn TestPlanesAABB_Injected(planes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, bounds: __il::ByRef<crate::UnityEngine::Bounds>) -> bool;
        }
    }
}
