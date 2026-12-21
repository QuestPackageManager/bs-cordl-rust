use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeBitArray")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeBitArray", feature = "Unity+Collections+NativeBitArray")]
    struct NativeBitArray {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub m_BitArray: __il::Gc<__il::Il2CppObject>,
            pub m_Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        consts {
            MaxCapacity: i32 = 2147483584i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+NativeBitArray+ReadOnly")]
            pub ReadOnly = crate::Unity::Collections::NativeBitArray_ReadOnly;
        }
        methods {
            inst fn AsNativeArray<T>() -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn AsReadOnly() -> crate::Unity::Collections::NativeBitArray_ReadOnly;
            inst fn CheckRead();
            inst fn CheckReadBounds<T>();
            inst fn CheckWrite();
            inst fn Clear();
            inst fn Copy_ByRefMut_i32_1(dstPos: i32, srcBitArray: __il::ByRefMut<crate::Unity::Collections::NativeBitArray>, srcPos: i32, numBits: i32) = "Copy";
            inst fn Copy_i32_0(dstPos: i32, srcPos: i32, numBits: i32) = "Copy";
            inst fn CountBits(pos: i32, numBits: i32) -> i32;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn Find_i32_1(pos: i32, count: i32, numBits: i32) -> i32 = "Find";
            inst fn Find_i32_i32_0(pos: i32, numBits: i32) -> i32 = "Find";
            inst fn GetBits(pos: i32, numBits: i32) -> u64;
            inst fn IsSet(pos: i32) -> bool;
            inst fn Resize(numBits: i32, options: crate::Unity::Collections::NativeArrayOptions);
            inst fn Set(pos: i32, value: bool);
            inst fn SetBits__cordl_bool0(pos: i32, value: bool, numBits: i32) = "SetBits";
            inst fn SetBits_u64_1(pos: i32, value: u64, numBits: i32) = "SetBits";
            inst fn SetCapacity(capacityInBits: i32);
            inst fn TestAll(pos: i32, numBits: i32) -> bool;
            inst fn TestAny(pos: i32, numBits: i32) -> bool;
            inst fn TestNone(pos: i32, numBits: i32) -> bool;
            inst fn TrimExcess();
            inst fn _ctor(numBits: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, options: crate::Unity::Collections::NativeArrayOptions) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Length() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeBitArray+ReadOnly")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeBitArray/ReadOnly", feature = "Unity+Collections+NativeBitArray+ReadOnly")]
    struct NativeBitArray_ReadOnly {
        fields {
            pub m_BitArray: crate::Unity::Collections::LowLevel::Unsafe::UnsafeBitArray_ReadOnly,
        }
        methods {
            inst fn CheckRead();
            inst fn CountBits(pos: i32, numBits: i32) -> i32;
            inst fn Find_i32_1(pos: i32, count: i32, numBits: i32) -> i32 = "Find";
            inst fn Find_i32_i32_0(pos: i32, numBits: i32) -> i32 = "Find";
            inst fn GetBits(pos: i32, numBits: i32) -> u64;
            inst fn IsSet(pos: i32) -> bool;
            inst fn TestAll(pos: i32, numBits: i32) -> bool;
            inst fn TestAny(pos: i32, numBits: i32) -> bool;
            inst fn TestNone(pos: i32, numBits: i32) -> bool;
            inst fn _ctor(data: __il::ByRefMut<crate::Unity::Collections::NativeBitArray>) = ".ctor";
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Length() -> i32;
        }
    }
}
