use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+UVEditing")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "UVEditing", feature = "UnityEngine+ProBuilder+MeshOperations+UVEditing")]
    class UVEditing: __il::Il2CppObject {
        methods {
            static fn AlignEdges(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faceToMove: __il::Gc<crate::UnityEngine::ProBuilder::Face>, edgeToAlignTo: crate::UnityEngine::ProBuilder::Edge, edgeToBeAligned: crate::UnityEngine::ProBuilder::Edge, channel: i32) -> bool;
            static fn ApplyUVs(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, uvs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, channel: i32, applyToMesh: bool);
            static fn AutoStitch(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, f1: __il::Gc<crate::UnityEngine::ProBuilder::Face>, f2: __il::Gc<crate::UnityEngine::ProBuilder::Face>, channel: i32) -> bool;
            static fn CollapseUVs(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, indexes: __il::Gc<__il::Il2CppArray<i32>>);
            static fn FindMinimalUV(uvs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, indices: __il::Gc<__il::Il2CppArray<i32>>, xMin: f32, yMin: f32) -> crate::UnityEngine::Vector2;
            static fn FitUVs(uvs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>;
            static fn GetUVs(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, channel: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>;
            static fn ProjectFacesAuto(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, channel: i32);
            static fn ProjectFacesBox_Vector2_i32_1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, lowerLeftAnchor: crate::UnityEngine::Vector2, channel: i32) = "ProjectFacesBox";
            static fn ProjectFacesBox_i32_0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, channel: i32) = "ProjectFacesBox";
            static fn ProjectFacesSphere(pb: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, indexes: __il::Gc<__il::Il2CppArray<i32>>, channel: i32);
            static fn SewUVs(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, indexes: __il::Gc<__il::Il2CppArray<i32>>, delta: f32);
            static fn SplitUVs_ProBuilderMesh_IEnumerable_1_0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) = "SplitUVs";
            static fn SplitUVs_ProBuilderMesh_IEnumerable_1_1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) = "SplitUVs";
        }
    }
}
