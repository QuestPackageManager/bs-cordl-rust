use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshWriteData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MeshWriteData", feature = "UnityEngine+UIElements+MeshWriteData")]
    class MeshWriteData: __il::Il2CppObject {
        fields {
            pub m_Vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>,
            pub m_Indices: crate::Unity::Collections::NativeSlice_1<u16>,
            pub currentIndex: i32,
            pub currentVertex: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
