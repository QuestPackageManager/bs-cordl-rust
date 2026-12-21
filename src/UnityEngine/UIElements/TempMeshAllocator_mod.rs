use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TempMeshAllocator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TempMeshAllocator", feature = "UnityEngine+UIElements+TempMeshAllocator")]
    struct TempMeshAllocator {
        fields {
            pub m_Handle: crate::System::Runtime::InteropServices::GCHandle,
        }
        methods {
            inst fn AllocateTempMesh(vertexCount: i32, indexCount: i32, vertices: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>, indices: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<u16>>);
            static fn Create(handle: crate::System::Runtime::InteropServices::GCHandle, allocator: __il::ByRefMut<crate::UnityEngine::UIElements::TempMeshAllocator>);
        }
    }
}
