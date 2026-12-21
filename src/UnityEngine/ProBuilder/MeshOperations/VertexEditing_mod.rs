use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+VertexEditing")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "VertexEditing", feature = "UnityEngine+ProBuilder+MeshOperations+VertexEditing")]
    class VertexEditing: __il::Il2CppObject {
        methods {
            static fn AlignEdgeWithDirection(edge: crate::UnityEngine::ProBuilder::EdgeLookup, commonIndex: i32) -> crate::UnityEngine::ProBuilder::Edge;
            static fn ExplodeVertex(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, edgeAndCommonIndex: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ProBuilder::SimpleTuple_2<__il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>, i32>>>, distance: f32, appendedVertices: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::List_1<i32>>>>>) -> __il::Gc<crate::UnityEngine::ProBuilder::FaceRebuildData>;
            static fn MergeVertices(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, indexes: __il::Gc<__il::Il2CppArray<i32>>, collapseToFirst: bool) -> i32;
            static fn SplitVertices_Edge0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edge: crate::UnityEngine::ProBuilder::Edge) = "SplitVertices";
            static fn SplitVertices_IEnumerable_1_1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, vertices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) = "SplitVertices";
            static fn WeldVertices(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, neighborRadius: f32) -> __il::Gc<__il::Il2CppArray<i32>>;
        }
    }
}
