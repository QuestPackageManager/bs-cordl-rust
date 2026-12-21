use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshHandles")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "MeshHandles", feature = "UnityEngine+ProBuilder+MeshHandles")]
    class MeshHandles: __il::Il2CppObject {
        methods {
            static fn CreateEdgeBillboardMesh_ICollection_1_1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, target: __il::Gc<crate::UnityEngine::Mesh>, edges: __il::Gc<crate::System::Collections::Generic::ICollection_1<crate::UnityEngine::ProBuilder::Edge>>) = "CreateEdgeBillboardMesh";
            static fn CreateEdgeBillboardMesh_ProBuilderMesh_Mesh0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, target: __il::Gc<crate::UnityEngine::Mesh>) = "CreateEdgeBillboardMesh";
            static fn CreateEdgeMesh_Il2CppArray1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, target: __il::Gc<crate::UnityEngine::Mesh>, edges: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>) = "CreateEdgeMesh";
            static fn CreateEdgeMesh_ProBuilderMesh_Mesh0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, target: __il::Gc<crate::UnityEngine::Mesh>) = "CreateEdgeMesh";
            static fn CreateFaceMesh(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, target: __il::Gc<crate::UnityEngine::Mesh>);
            static fn CreateFaceMeshFromFaces(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, target: __il::Gc<crate::UnityEngine::Mesh>);
            static fn CreatePointBillboardMesh_IList_1_Mesh1(positions: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>, target: __il::Gc<crate::UnityEngine::Mesh>) = "CreatePointBillboardMesh";
            static fn CreatePointBillboardMesh_Mesh0(positions: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>, target: __il::Gc<crate::UnityEngine::Mesh>) = "CreatePointBillboardMesh";
            static fn CreatePointMesh(positions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>, target: __il::Gc<crate::UnityEngine::Mesh>);
            static fn CreateVertexMesh_IList_1_1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, target: __il::Gc<crate::UnityEngine::Mesh>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) = "CreateVertexMesh";
            static fn CreateVertexMesh_ProBuilderMesh_Mesh0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, target: __il::Gc<crate::UnityEngine::Mesh>) = "CreateVertexMesh";
        }
    }
}
