use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+Memory")]
cordl_type! {
    #[il2cpp("Unity.Collections", "Memory", feature = "Unity+Collections+Memory")]
    struct Memory, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        consts {
            k_MaximumRamSizeInBytes: i64 = 1099511627776i64;
        }
        types {
            #[cfg(feature = "Unity+Collections+Memory+Array")]
            pub Array = crate::Unity::Collections::Memory_Array;
            #[cfg(feature = "Unity+Collections+Memory+Unmanaged")]
            pub Unmanaged = crate::Unity::Collections::Memory_Unmanaged;
        }
        methods {
            static fn CheckByteCountIsReasonable(_cordl_size: i64);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+Memory+Array")]
cordl_type! {
    #[il2cpp("Unity.Collections", "Memory/Array", feature = "Unity+Collections+Memory+Array")]
    struct Memory_Array, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn Clear<T>(pointer: __il::Gc<__il::Il2CppObject>, count: i64);
            static fn Copy<T>(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, count: i64);
            static fn Set<T>(pointer: __il::Gc<__il::Il2CppObject>, count: i64, t: T);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+Memory+Unmanaged")]
cordl_type! {
    #[il2cpp("Unity.Collections", "Memory/Unmanaged", feature = "Unity+Collections+Memory+Unmanaged")]
    struct Memory_Unmanaged, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "Unity+Collections+Memory+Unmanaged+Array")]
            pub Array = crate::Unity::Collections::Memory_Unmanaged_Array;
        }
        methods {
            static fn Allocate_AllocatorManager_AllocatorHandle1<T>(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> __il::Gc<__il::Il2CppObject> = "Allocate";
            static fn Allocate_i64_i32_AllocatorManager_AllocatorHandle0(_cordl_size: i64, align: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> __il::Gc<__il::Il2CppObject> = "Allocate";
            static fn Free_Il2CppObject_AllocatorManager_AllocatorHandle0(pointer: __il::Gc<__il::Il2CppObject>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = "Free";
            static fn Free_Il2CppObject_AllocatorManager_AllocatorHandle1<T>(pointer: __il::Gc<__il::Il2CppObject>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = "Free";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+Memory+Unmanaged+Array")]
cordl_type! {
    #[il2cpp("Unity.Collections", "Memory/Unmanaged/Array", feature = "Unity+Collections+Memory+Unmanaged+Array")]
    struct Memory_Unmanaged_Array, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn Allocate<T>(count: i64, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> __il::Gc<__il::Il2CppObject>;
            static fn CustomResize(oldPointer: __il::Gc<__il::Il2CppObject>, oldCount: i64, newCount: i64, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, _cordl_size: i64, align: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn Free<T>(pointer: __il::Gc<__il::Il2CppObject>, count: i64, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            static fn IsCustom(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> bool;
            static fn Resize_Il2CppObject_i64_i64_AllocatorManager_AllocatorHandle1<T>(oldPointer: __il::Gc<__il::Il2CppObject>, oldCount: i64, newCount: i64, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> __il::Gc<__il::Il2CppObject> = "Resize";
            static fn Resize_i64_i32_0(oldPointer: __il::Gc<__il::Il2CppObject>, oldCount: i64, newCount: i64, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, _cordl_size: i64, align: i32) -> __il::Gc<__il::Il2CppObject> = "Resize";
        }
    }
}
