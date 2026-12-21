use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+MeshInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "MeshInfo", feature = "UnityEngine+TextCore+Text+MeshInfo")]
    struct MeshInfo {
        fields {
            pub vertexCount: i32,
            pub vertexData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextCoreVertex>>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub vertexBufferSize: i32,
            pub applySDF: bool,
            pub glyphRenderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode,
        }
        methods {
            inst fn Clear(uploadChanges: bool);
            inst fn ClearUnusedVertices();
            inst fn ResizeMeshInfo(_cordl_size: i32, isIMGUI: bool);
            inst fn _ctor(_cordl_size: i32, isIMGUI: bool) = ".ctor";
        }
    }
}
