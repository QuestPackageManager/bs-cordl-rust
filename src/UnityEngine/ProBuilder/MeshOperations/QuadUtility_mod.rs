use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+QuadUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "QuadUtility", feature = "UnityEngine+ProBuilder+MeshOperations+QuadUtility")]
    class QuadUtility: __il::Il2CppObject {
        methods {
            static fn GetBestQuadConnection(wing: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>, connections: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::ProBuilder::EdgeLookup, f32>>) -> __il::Gc<crate::UnityEngine::ProBuilder::Face>;
            static fn GetQuadScore(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, left: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>, right: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>, normalThreshold: f32) -> f32;
            static fn ToQuads(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, smoothing: bool) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
        }
    }
}
