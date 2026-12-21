use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+InternalMeshUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "InternalMeshUtility", feature = "UnityEngine+ProBuilder+MeshOperations+InternalMeshUtility")]
    class InternalMeshUtility: __il::Il2CppObject {
        methods {
            static fn AverageNormalWithIndexes(shared: __il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>, all: __il::Gc<__il::Il2CppArray<i32>>, norm: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>) -> crate::UnityEngine::Vector3;
            static fn CreateMeshWithTransform(t: __il::Gc<crate::UnityEngine::Transform>, preserveFaces: bool) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn FilterUnusedSubmeshIndexes(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
            static fn ResetPbObjectWithMeshFilter(pb: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, preserveFaces: bool) -> bool;
        }
    }
}
