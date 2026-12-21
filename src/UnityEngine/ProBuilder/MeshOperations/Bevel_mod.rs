use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+Bevel")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "Bevel", feature = "UnityEngine+ProBuilder+MeshOperations+Bevel")]
    class Bevel: __il::Il2CppObject {
        methods {
            static fn BevelEdges(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edges: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ProBuilder::Edge>>, amount: f32) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
            static fn GetBridgeFaces(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, left: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>, right: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>, holes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ProBuilder::SimpleTuple_2<__il::Gc<crate::UnityEngine::ProBuilder::FaceRebuildData>, __il::Gc<crate::System::Collections::Generic::List_1<i32>>>>>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::FaceRebuildData>>>;
            static fn GetLeadingEdge(wing: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>, common: i32) -> crate::UnityEngine::ProBuilder::Edge;
            static fn SlideEdge(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, we: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>, amount: f32);
        }
    }
}
