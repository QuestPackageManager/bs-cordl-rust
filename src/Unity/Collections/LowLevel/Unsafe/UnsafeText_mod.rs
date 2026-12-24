use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeText")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeText", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeText")]
    struct UnsafeText {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::IIndexable_1<u8>,
            crate::Unity::Collections::INativeDisposable,
            crate::Unity::Collections::INativeList_1<u8>,
            crate::Unity::Collections::IUTF8Bytes,
        }
        fields {
            pub m_UntypedListData: crate::Unity::Collections::LowLevel::Unsafe::UntypedUnsafeList,
        }
        consts {
            MaxCapacity: i32 = 2147483646i32;
        }
        methods {
            static fn Alloc(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> __il::Gc<__il::Il2CppObject>;
            static fn CheckCapacityInRange(value: i32, length: i32);
            inst fn CheckIndexInRange(index: i32);
            inst fn Clear();
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn ElementAt(index: i32) -> u8 as __il::ByRefMut<u8>;
            static fn Free(data: __il::Gc<__il::Il2CppObject>);
            inst fn GetUnsafePtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn ThrowCopyError(error: crate::Unity::Collections::CopyError, source: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryResize(newLength: i32, clearOptions: crate::Unity::Collections::NativeArrayOptions) -> bool;
            inst fn _ctor(capacity: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> u8;
            inst fn get_Length() -> i32;
            inst fn set_Capacity(value: i32);
            inst fn set_Item(index: i32, value: u8);
            inst fn set_Length(value: i32);
        }
    }
}
