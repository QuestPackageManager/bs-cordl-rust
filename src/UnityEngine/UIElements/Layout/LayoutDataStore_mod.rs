use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutDataStore")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutDataStore", feature = "UnityEngine+UIElements+Layout+LayoutDataStore")]
    struct LayoutDataStore {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_MemoryLabel: crate::Unity::Collections::MemoryLabel,
            pub m_Data: __il::Gc<__il::Il2CppObject>,
        }
        consts {
            k_ChunkSize: i32 = 32768i32;
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutDataStore+Chunk")]
            pub Chunk = crate::UnityEngine::UIElements::Layout::LayoutDataStore_Chunk;
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutDataStore+ComponentDataStore")]
            pub ComponentDataStore = crate::UnityEngine::UIElements::Layout::LayoutDataStore_ComponentDataStore;
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutDataStore+Data")]
            pub Data = crate::UnityEngine::UIElements::Layout::LayoutDataStore_Data;
        }
        methods {
            inst fn Allocate_ByRef1<T0>(component0: __il::ByRef<T0>) -> crate::UnityEngine::UIElements::Layout::LayoutHandle = "Allocate";
            inst fn Allocate_ByRef_ByRef_ByRef_ByRef2<T0, T1, T2, T3>(component0: __il::ByRef<T0>, component1: __il::ByRef<T1>, component2: __il::ByRef<T2>, component3: __il::ByRef<T3>) -> crate::UnityEngine::UIElements::Layout::LayoutHandle = "Allocate";
            inst fn Allocate_Il2CppObject_i32_0(data: __il::Gc<__il::Il2CppObject>, count: i32) -> crate::UnityEngine::UIElements::Layout::LayoutHandle = "Allocate";
            inst fn Dispose();
            inst fn Exists(handle: __il::ByRef<crate::UnityEngine::UIElements::Layout::LayoutHandle>) -> bool;
            inst fn Free(handle: __il::ByRef<crate::UnityEngine::UIElements::Layout::LayoutHandle>);
            inst fn GetComponentDataPtr(index: i32, componentIndex: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn GetNextFreeIndex(ptr: __il::Gc<__il::Il2CppObject>, index: i32) -> i32;
            inst fn IncreaseCapacity();
            static fn ResizeArray(fromPtr: __il::Gc<__il::Il2CppObject>, fromCount: i64, toCount: i64, _cordl_size: i64, align: i32, label: crate::Unity::Collections::MemoryLabel) -> __il::Gc<__il::Il2CppObject>;
            inst fn ResizeCapacity(capacity: i32);
            static fn SetNextFreeIndex(ptr: __il::Gc<__il::Il2CppObject>, index: i32, value: i32);
            inst fn _ctor(components: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::Layout::ComponentType>>, labels: crate::System::ReadOnlySpan_1<crate::Unity::Collections::MemoryLabel>, initialCapacity: i32, allocator: crate::Unity::Collections::Allocator) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutDataStore+Chunk")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutDataStore/Chunk", feature = "UnityEngine+UIElements+Layout+LayoutDataStore+Chunk")]
    struct LayoutDataStore_Chunk {
        fields {
            pub Buffer: __il::Gc<__il::Il2CppObject>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutDataStore+ComponentDataStore")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutDataStore/ComponentDataStore", feature = "UnityEngine+UIElements+Layout+LayoutDataStore+ComponentDataStore")]
    struct LayoutDataStore_ComponentDataStore {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub MemoryLabel: crate::Unity::Collections::MemoryLabel,
            pub Size: i32,
            pub ComponentCountPerChunk: i32,
            pub ChunkCount: i32,
            pub m_Chunks: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Dispose();
            inst fn GetComponentDataPtr(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn ResizeCapacity(capacity: i32);
            inst fn _ctor(_cordl_size: i32, allocLabel: crate::Unity::Collections::MemoryLabel) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutDataStore+Data")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutDataStore/Data", feature = "UnityEngine+UIElements+Layout+LayoutDataStore+Data")]
    struct LayoutDataStore_Data {
        fields {
            pub Capacity: i32,
            pub NextFreeIndex: i32,
            pub ComponentCount: i32,
            pub Versions: __il::Gc<__il::Il2CppObject>,
            pub Components: __il::Gc<__il::Il2CppObject>,
        }
    }
}
