use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+SelectPathFaces")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "SelectPathFaces", feature = "UnityEngine+ProBuilder+SelectPathFaces")]
    class SelectPathFaces: __il::Il2CppObject {
        methods {
            static fn Dijkstra(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, start: i32) -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn GetMinimalPath(predecessors: __il::Gc<__il::Il2CppArray<i32>>, start: i32, end: i32) -> __il::Gc<crate::System::Collections::Generic::List_1<i32>>;
            static fn GetPath(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, start: i32, end: i32) -> __il::Gc<crate::System::Collections::Generic::List_1<i32>>;
            static fn GetWeight(face1: i32, face2: i32, mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) -> f32;
        }
    }
}
