use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+EdgeUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "EdgeUtility", feature = "UnityEngine+ProBuilder+EdgeUtility")]
    class EdgeUtility: __il::Il2CppObject {
        methods {
            static fn AllTriangles(edges: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn Contains_Edge0(edges: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>, edge: crate::UnityEngine::ProBuilder::Edge) -> bool = "Contains";
            static fn Contains_i32_i32_1(edges: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>, x: i32, y: i32) -> bool = "Contains";
            static fn GetEdgeWithSharedVertexHandles(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edge: crate::UnityEngine::ProBuilder::Edge) -> crate::UnityEngine::ProBuilder::Edge;
            static fn GetFace(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edge: crate::UnityEngine::ProBuilder::Edge) -> __il::Gc<crate::UnityEngine::ProBuilder::Face>;
            static fn GetSharedVertexHandleEdge(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edge: crate::UnityEngine::ProBuilder::Edge) -> crate::UnityEngine::ProBuilder::Edge;
            static fn GetSharedVertexHandleEdges(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edges: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::Edge>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::Edge>>;
            static fn IndexOf(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edges: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ProBuilder::Edge>>, edge: crate::UnityEngine::ProBuilder::Edge) -> i32;
            static fn ValidateEdge(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edge: crate::UnityEngine::ProBuilder::Edge, validEdge: __il::ByRefMut<crate::UnityEngine::ProBuilder::SimpleTuple_2<__il::Gc<crate::UnityEngine::ProBuilder::Face>, crate::UnityEngine::ProBuilder::Edge>>) -> bool;
        }
    }
}
