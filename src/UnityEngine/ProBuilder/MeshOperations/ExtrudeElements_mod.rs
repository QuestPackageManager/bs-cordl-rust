use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+ExtrudeElements")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "ExtrudeElements", feature = "UnityEngine+ProBuilder+MeshOperations+ExtrudeElements")]
    class ExtrudeElements: __il::Il2CppObject {
        methods {
            static fn DetachFaces_ProBuilderMesh_IEnumerable_1_0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>> = "DetachFaces";
            static fn DetachFaces__cordl_bool1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, deleteSourceFaces: bool) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>> = "DetachFaces";
            static fn ExtrudeAsGroups(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, compensateAngleVertexDistance: bool, distance: f32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
            static fn ExtrudePerFace(pb: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, distance: f32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
            static fn Extrude_ExtrudeMethod_f32_0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, method: crate::UnityEngine::ProBuilder::ExtrudeMethod, distance: f32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>> = "Extrude";
            static fn Extrude_f32__cordl_bool__cordl_bool1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edges: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::Edge>>, distance: f32, extrudeAsGroup: bool, enableManifoldExtrude: bool) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>> = "Extrude";
            static fn GetFaceGroups(wings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>>>;
            static fn GetPerimeterEdges(faces: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::ProBuilder::EdgeLookup, __il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
        }
    }
}
