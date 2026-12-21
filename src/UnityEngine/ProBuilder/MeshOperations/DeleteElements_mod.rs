use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+DeleteElements")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "DeleteElements", feature = "UnityEngine+ProBuilder+MeshOperations+DeleteElements")]
    class DeleteElements: __il::Il2CppObject {
        methods {
            static fn DeleteFace(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn DeleteFaces_IEnumerable_1_0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) -> __il::Gc<__il::Il2CppArray<i32>> = "DeleteFaces";
            static fn DeleteFaces_IList_1_1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faceIndexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> __il::Gc<__il::Il2CppArray<i32>> = "DeleteFaces";
            static fn DeleteVertices(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, distinctIndexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            static fn RemoveDegenerateTriangles(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn RemoveUnusedVertices(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) -> __il::Gc<__il::Il2CppArray<i32>>;
        }
    }
}
