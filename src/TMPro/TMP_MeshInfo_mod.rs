use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_MeshInfo")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_MeshInfo", feature = "TMPro+TMP_MeshInfo")]
    struct TMP_MeshInfo {
        fields {
            pub mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub vertexCount: i32,
            pub vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub normals: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub tangents: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub uvs0: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub uvs2: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>,
            pub colors32: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>,
            pub triangles: __il::Gc<__il::Il2CppArray<i32>>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            inst fn ClearUnusedVertices_0() = "ClearUnusedVertices";
            inst fn ClearUnusedVertices_i32_1(startIndex: i32) = "ClearUnusedVertices";
            inst fn ClearUnusedVertices_i32__cordl_bool2(startIndex: i32, updateMesh: bool) = "ClearUnusedVertices";
            inst fn Clear_0() = "Clear";
            inst fn Clear__cordl_bool1(uploadChanges: bool) = "Clear";
            inst fn ResizeMeshInfo__cordl_bool1(_cordl_size: i32, isVolumetric: bool) = "ResizeMeshInfo";
            inst fn ResizeMeshInfo_i32_0(_cordl_size: i32) = "ResizeMeshInfo";
            inst fn SortGeometry_IList_1_1(sortingOrder: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) = "SortGeometry";
            inst fn SortGeometry_VertexSortingOrder0(order: crate::TMPro::VertexSortingOrder) = "SortGeometry";
            inst fn SwapVertexData(src: i32, dst: i32);
            inst fn _ctor_Mesh_i32_0(mesh: __il::Gc<crate::UnityEngine::Mesh>, _cordl_size: i32) = ".ctor";
            inst fn _ctor__cordl_bool1(mesh: __il::Gc<crate::UnityEngine::Mesh>, _cordl_size: i32, isVolumetric: bool) = ".ctor";
        }
    }
}
