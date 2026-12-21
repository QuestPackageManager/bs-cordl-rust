use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Smoothing")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Smoothing", feature = "UnityEngine+ProBuilder+Smoothing")]
    class Smoothing: __il::Il2CppObject {
        consts {
            smoothRangeMax: i32 = 30i32;
            smoothRangeMin: i32 = 1i32;
            smoothingGroupNone: i32 = 0i32;
        }
        methods {
            static fn ApplySmoothingGroups_Il2CppArray1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, angleThreshold: f32, normals: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>) = "ApplySmoothingGroups";
            static fn ApplySmoothingGroups_ProBuilderMesh_IEnumerable_1_f32_0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, angleThreshold: f32) = "ApplySmoothingGroups";
            static fn FindSoftEdgesRecursive(normals: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, wing: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>, angleThreshold: f32, processed: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) -> bool;
            static fn GetNextUnusedSmoothingGroup(start: i32, used: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>) -> i32;
            static fn GetUnusedSmoothingGroup(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) -> i32;
            static fn IsSmooth(index: i32) -> bool;
            static fn IsSoftEdge(normals: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, left: crate::UnityEngine::ProBuilder::EdgeLookup, right: crate::UnityEngine::ProBuilder::EdgeLookup, threshold: f32) -> bool;
        }
    }
}
