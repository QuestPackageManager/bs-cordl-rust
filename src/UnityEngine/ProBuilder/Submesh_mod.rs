use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Submesh")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Submesh", feature = "UnityEngine+ProBuilder+Submesh")]
    class Submesh: __il::Il2CppObject {
        fields {
            pub m_Indexes: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_Topology: crate::UnityEngine::MeshTopology,
            pub m_SubmeshIndex: i32,
        }
        methods {
            static fn GetSubmeshCount(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) -> i32;
            static fn GetSubmeshes(faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, submeshCount: i32, preferredTopology: crate::UnityEngine::MeshTopology) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Submesh>>>;
            static fn MapFaceMaterialsToSubmeshIndex(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
            ctor fn New_Mesh_i32_1(mesh: __il::Gc<crate::UnityEngine::Mesh>, subMeshIndex: i32);
            ctor fn New_i32_MeshTopology_IEnumerable_1_0(submeshIndex: i32, topology: crate::UnityEngine::MeshTopology, indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Mesh_i32_1(mesh: __il::Gc<crate::UnityEngine::Mesh>, subMeshIndex: i32) = ".ctor";
            inst fn _ctor_i32_MeshTopology_IEnumerable_1_0(submeshIndex: i32, topology: crate::UnityEngine::MeshTopology, indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) = ".ctor";
            inst fn get_indexes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            inst fn get_submeshIndex() -> i32;
            inst fn get_topology() -> crate::UnityEngine::MeshTopology;
            inst fn set_indexes(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            inst fn set_submeshIndex(value: i32);
            inst fn set_topology(value: crate::UnityEngine::MeshTopology);
        }
    }
}
