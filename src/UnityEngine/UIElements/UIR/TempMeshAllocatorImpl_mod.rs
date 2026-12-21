use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+TempMeshAllocatorImpl")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "TempMeshAllocatorImpl", feature = "UnityEngine+UIElements+UIR+TempMeshAllocatorImpl")]
    class TempMeshAllocatorImpl: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_GCHandle: crate::System::Runtime::InteropServices::GCHandle,
            pub m_ThreadData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::UIR::TempMeshAllocatorImpl_ThreadData>>,
            pub m_VertexPool: __il::Gc<crate::UnityEngine::UIElements::UIR::TempAllocator_1<crate::UnityEngine::UIElements::Vertex>>,
            pub m_IndexPool: __il::Gc<crate::UnityEngine::UIElements::UIR::TempAllocator_1<u16>>,
            pub _disposed_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+TempMeshAllocatorImpl+ThreadData")]
            pub ThreadData = crate::UnityEngine::UIElements::UIR::TempMeshAllocatorImpl_ThreadData;
        }
        methods {
            inst fn Allocate<T>(count: i32, alignment: i32) -> crate::Unity::Collections::NativeSlice_1<T>;
            inst fn AllocateTempMesh(vertexCount: i32, indexCount: i32, vertices: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>, indices: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<u16>>);
            inst fn Clear();
            inst fn CreateNativeHandle(allocator: __il::ByRefMut<crate::UnityEngine::UIElements::TempMeshAllocator>);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+TempMeshAllocatorImpl+ThreadData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "TempMeshAllocatorImpl/ThreadData", feature = "UnityEngine+UIElements+UIR+TempMeshAllocatorImpl+ThreadData")]
    struct TempMeshAllocatorImpl_ThreadData {
        fields {
            pub allocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::IntPtr>>,
        }
    }
}
