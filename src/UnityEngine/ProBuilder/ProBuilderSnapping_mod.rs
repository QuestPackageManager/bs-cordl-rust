use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ProBuilderSnapping")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ProBuilderSnapping", feature = "UnityEngine+ProBuilder+ProBuilderSnapping")]
    class ProBuilderSnapping: __il::Il2CppObject {
        consts {
            k_MaxRaySnapDistance: f32 = f32::INFINITY;
        }
        methods {
            static fn GetSnappingMaskBasedOnNormalVector(normal: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn IsCardinalDirection(direction: crate::UnityEngine::Vector3) -> bool;
            static fn SnapValueOnRay(ray: crate::UnityEngine::Ray, distance: f32, snap: f32, mask: crate::UnityEngine::ProBuilder::Vector3Mask) -> crate::UnityEngine::Vector3;
            static fn SnapVertices(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, snap: crate::UnityEngine::Vector3);
            static fn Snap_Vector3_Vector3_1(val: crate::UnityEngine::Vector3, snap: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "Snap";
            static fn Snap_f32_f32_0(val: f32, snap: f32) -> f32 = "Snap";
        }
    }
}
