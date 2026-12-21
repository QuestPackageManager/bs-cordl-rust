use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GeometryUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "GeometryUtility", feature = "UnityEngine+GeometryUtility")]
    class GeometryUtility: __il::Il2CppObject {
        methods {
            static fn CalculateFrustumPlanes_ByRef_Span_1_1(worldToProjectionMatrix: __il::ByRef<crate::UnityEngine::Matrix4x4>, planes: crate::System::Span_1<crate::UnityEngine::Plane>) = "CalculateFrustumPlanes";
            static fn CalculateFrustumPlanes_Camera_Il2CppArray0(camera: __il::Gc<crate::UnityEngine::Camera>, planes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>) = "CalculateFrustumPlanes";
            static fn CalculateFrustumPlanes_Matrix4x4_Il2CppArray2(worldToProjectionMatrix: crate::UnityEngine::Matrix4x4, planes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>) = "CalculateFrustumPlanes";
            static fn Internal_ExtractPlanes(planes: crate::System::Span_1<crate::UnityEngine::Plane>, worldToProjectionMatrix: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            static fn Internal_ExtractPlanes_Injected(planes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, worldToProjectionMatrix: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            static fn Internal_TestPlanesAABB(planes: crate::System::ReadOnlySpan_1<crate::UnityEngine::Plane>, bounds: __il::ByRef<crate::UnityEngine::Bounds>) -> bool;
            static fn Internal_TestPlanesAABB_Injected(planes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, bounds: __il::ByRef<crate::UnityEngine::Bounds>) -> bool;
            static fn TestPlanesAABB(planes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>, bounds: crate::UnityEngine::Bounds) -> bool;
        }
    }
}
