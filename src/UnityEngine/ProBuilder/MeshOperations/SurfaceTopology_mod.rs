use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+SurfaceTopology")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "SurfaceTopology", feature = "UnityEngine+ProBuilder+MeshOperations+SurfaceTopology")]
    class SurfaceTopology: __il::Il2CppObject {
        methods {
            static fn BreakFaceIntoTris(face: __il::Gc<crate::UnityEngine::ProBuilder::Face>, vertices: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::FaceRebuildData>>>;
            static fn ConformNormals(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) -> __il::Gc<crate::UnityEngine::ProBuilder::ActionResult>;
            static fn ConformOppositeNormal(source: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>) -> __il::Gc<crate::UnityEngine::ProBuilder::ActionResult>;
            static fn FlipEdge(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> bool;
            static fn GetCommonEdgeInWindingOrder(wing: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>) -> crate::UnityEngine::ProBuilder::Edge;
            static fn GetWindingFlags(edge: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>, flag: bool, flags: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::ProBuilder::Face>, bool>>);
            static fn GetWindingOrder_IList_1_2(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>) -> crate::UnityEngine::ProBuilder::WindingOrder = "GetWindingOrder";
            static fn GetWindingOrder_IList_1_IList_1_1(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> crate::UnityEngine::ProBuilder::WindingOrder = "GetWindingOrder";
            static fn GetWindingOrder_ProBuilderMesh_Face0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> crate::UnityEngine::ProBuilder::WindingOrder = "GetWindingOrder";
            static fn MatchNormal(source: __il::Gc<crate::UnityEngine::ProBuilder::Face>, target: __il::Gc<crate::UnityEngine::ProBuilder::Face>, lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>);
            static fn ToTriangles(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
        }
    }
}
