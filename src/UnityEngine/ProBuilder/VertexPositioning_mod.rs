use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+VertexPositioning")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "VertexPositioning", feature = "UnityEngine+ProBuilder+VertexPositioning")]
    class VertexPositioning: __il::Il2CppObject {
        methods {
            static fn SetSharedVertexPosition(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, sharedVertexHandle: i32, position: crate::UnityEngine::Vector3);
            static fn SetSharedVertexValues(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, sharedVertexHandle: i32, vertex: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>);
            static fn TranslateVerticesInWorldSpace_ProBuilderMesh_Il2CppArray_Vector3_0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, indexes: __il::Gc<__il::Il2CppArray<i32>>, offset: crate::UnityEngine::Vector3) = "TranslateVerticesInWorldSpace";
            static fn TranslateVerticesInWorldSpace_f32__cordl_bool1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, indexes: __il::Gc<__il::Il2CppArray<i32>>, offset: crate::UnityEngine::Vector3, snapValue: f32, snapAxisOnly: bool) = "TranslateVerticesInWorldSpace";
            static fn TranslateVerticesInternal(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, indices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, offset: crate::UnityEngine::Vector3);
            static fn TranslateVertices_ProBuilderMesh_IEnumerable_1_Vector3_0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, offset: crate::UnityEngine::Vector3) = "TranslateVertices";
            static fn TranslateVertices_ProBuilderMesh_IEnumerable_1_Vector3_1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edges: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::Edge>>, offset: crate::UnityEngine::Vector3) = "TranslateVertices";
            static fn TranslateVertices_ProBuilderMesh_IEnumerable_1_Vector3_2(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, offset: crate::UnityEngine::Vector3) = "TranslateVertices";
            static fn VerticesInWorldSpace(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
        }
    }
}
