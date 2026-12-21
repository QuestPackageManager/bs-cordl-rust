use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+MeshInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "MeshInfo", feature = "UnityEngine+TextCore+Text+MeshInfo")]
    struct MeshInfo {
        fields {
            pub vertexCount: i32,
            pub vertexData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextCoreVertex>>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub normals: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub tangents: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub vertexBufferSize: i32,
            pub uvs0: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub uvs2: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>,
            pub colors32: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>,
            pub triangles: __il::Gc<__il::Il2CppArray<i32>>,
            pub vertexDataLayout: crate::UnityEngine::TextCore::Text::VertexDataLayout,
            pub applySDF: bool,
            pub glyphRenderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode,
        }
        methods {
            inst fn Clear(uploadChanges: bool);
            inst fn ClearUnusedVertices();
            inst fn ResizeMeshInfo(_cordl_size: i32, isIMGUI: bool);
            inst fn SortGeometry(order: crate::UnityEngine::TextCore::Text::VertexSortingOrder);
            inst fn SwapVertexData(src: i32, dst: i32);
            inst fn _ctor(_cordl_size: i32, layout: crate::UnityEngine::TextCore::Text::VertexDataLayout, isIMGUI: bool) = ".ctor";
        }
    }
}
