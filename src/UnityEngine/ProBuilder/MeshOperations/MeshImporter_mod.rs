use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+MeshImporter")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "MeshImporter", feature = "UnityEngine+ProBuilder+MeshOperations+MeshImporter")]
    class MeshImporter: __il::Il2CppObject {
        fields {
            pub m_SourceMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_SourceMaterials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
            pub m_Destination: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>,
            pub m_Vertices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>,
        }
        methods {
            inst fn Import_GameObject_MeshImportSettings0(go: __il::Gc<crate::UnityEngine::GameObject>, importSettings: __il::Gc<crate::UnityEngine::ProBuilder::MeshOperations::MeshImportSettings>) -> bool = "Import";
            inst fn Import_MeshImportSettings1(importSettings: __il::Gc<crate::UnityEngine::ProBuilder::MeshOperations::MeshImportSettings>) = "Import";
            ctor fn New_GameObject0(gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            ctor fn New_Mesh_Il2CppArray_ProBuilderMesh1(sourceMesh: __il::Gc<crate::UnityEngine::Mesh>, sourceMaterials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>, destination: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
            ctor fn New_ProBuilderMesh2(destination: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
            inst fn _ctor_GameObject0(gameObject: __il::Gc<crate::UnityEngine::GameObject>) = ".ctor";
            inst fn _ctor_Mesh_Il2CppArray_ProBuilderMesh1(sourceMesh: __il::Gc<crate::UnityEngine::Mesh>, sourceMaterials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>, destination: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) = ".ctor";
            inst fn _ctor_ProBuilderMesh2(destination: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) = ".ctor";
        }
    }
}
