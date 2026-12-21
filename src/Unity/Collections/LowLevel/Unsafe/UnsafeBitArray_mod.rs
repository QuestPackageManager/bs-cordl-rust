use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeBitArray")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeBitArray", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeBitArray")]
    struct UnsafeBitArray {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub Length: i32,
            pub Capacity: i32,
            pub Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        consts {
            MaxCapacity: i32 = 2147483584i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeBitArray+ReadOnly")]
            pub ReadOnly = crate::Unity::Collections::LowLevel::Unsafe::UnsafeBitArray_ReadOnly;
        }
        methods {
            static fn Alloc(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> __il::Gc<__il::Il2CppObject>;
            inst fn AsReadOnly() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeBitArray_ReadOnly;
            inst fn CheckArgs(pos: i32, numBits: i32);
            static fn CheckArgsCopy(dstBitArray: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeBitArray>, dstPos: i32, srcBitArray: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeBitArray>, srcPos: i32, numBits: i32);
            inst fn CheckArgsPosCount(begin: i32, count: i32, numBits: i32);
            inst fn CheckArgsUlong(pos: i32, numBits: i32);
            static fn CheckSizeMultipleOf8(sizeInBytes: i32);
            inst fn Clear();
            inst fn CopyUlong(dstPos: i32, srcBitArray: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeBitArray>, srcPos: i32, numBits: i32);
            inst fn Copy_ByRefMut_i32_1(dstPos: i32, srcBitArray: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeBitArray>, srcPos: i32, numBits: i32) = "Copy";
            inst fn Copy_i32_0(dstPos: i32, srcPos: i32, numBits: i32) = "Copy";
            inst fn CountBits(pos: i32, numBits: i32) -> i32;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn Find_i32_1(pos: i32, count: i32, numBits: i32) -> i32 = "Find";
            inst fn Find_i32_i32_0(pos: i32, numBits: i32) -> i32 = "Find";
            static fn Free(data: __il::Gc<__il::Il2CppObject>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            inst fn GetBits(pos: i32, numBits: i32) -> u64;
            inst fn IsSet(pos: i32) -> bool;
            inst fn Realloc(capacityInBits: i32);
            inst fn Resize(numBits: i32, options: crate::Unity::Collections::NativeArrayOptions);
            inst fn SetBits__cordl_bool0(pos: i32, value: bool, numBits: i32) = "SetBits";
            inst fn SetBits_u64_1(pos: i32, value: u64, numBits: i32) = "SetBits";
            inst fn SetCapacity(capacityInBits: i32);
            static fn Set_Il2CppObject_i32__cordl_bool0(ptr: __il::Gc<__il::Il2CppObject>, pos: i32, value: bool) = "Set";
            inst fn Set_i32__cordl_bool1(pos: i32, value: bool) = "Set";
            inst fn TestAll(pos: i32, numBits: i32) -> bool;
            inst fn TestAny(pos: i32, numBits: i32) -> bool;
            inst fn TestNone(pos: i32, numBits: i32) -> bool;
            inst fn TrimExcess();
            inst fn _ctor_Il2CppObject_i32_AllocatorManager_AllocatorHandle0(ptr: __il::Gc<__il::Il2CppObject>, sizeInBytes: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn _ctor_i32_AllocatorManager_AllocatorHandle_NativeArrayOptions1(numBits: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, options: crate::Unity::Collections::NativeArrayOptions) = ".ctor";
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeBitArray+ReadOnly")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeBitArray/ReadOnly", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeBitArray+ReadOnly")]
    struct UnsafeBitArray_ReadOnly {
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub Length: i32,
        }
        methods {
            inst fn CheckArgs(pos: i32, numBits: i32);
            inst fn CheckArgsPosCount(begin: i32, count: i32, numBits: i32);
            inst fn CheckArgsUlong(pos: i32, numBits: i32);
            inst fn CountBits(pos: i32, numBits: i32) -> i32;
            inst fn Find_i32_1(pos: i32, count: i32, numBits: i32) -> i32 = "Find";
            inst fn Find_i32_i32_0(pos: i32, numBits: i32) -> i32 = "Find";
            inst fn GetBits(pos: i32, numBits: i32) -> u64;
            inst fn IsSet(pos: i32) -> bool;
            inst fn TestAll(pos: i32, numBits: i32) -> bool;
            inst fn TestAny(pos: i32, numBits: i32) -> bool;
            inst fn TestNone(pos: i32, numBits: i32) -> bool;
            inst fn _ctor(ptr: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
        }
    }
}
