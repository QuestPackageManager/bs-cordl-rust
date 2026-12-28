use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+CollectionHelper")]
cordl_type! {
    #[il2cpp("Unity.Collections", "CollectionHelper", feature = "Unity+Collections+CollectionHelper")]
    class CollectionHelper: __il::Il2CppObject {
        consts {
            CacheLineSize: i32 = 64i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+CollectionHelper+DummyJob")]
            pub DummyJob = crate::Unity::Collections::CollectionHelper_DummyJob;
            #[cfg(feature = "Unity+Collections+CollectionHelper+LongDoubleUnion")]
            pub LongDoubleUnion = crate::Unity::Collections::CollectionHelper_LongDoubleUnion;
        }
        methods {
            static fn AlignPointer(ptr: __il::Gc<__il::Il2CppObject>, alignmentPowerOfTwo: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn Align_i32_i32_0(_cordl_size: i32, alignmentPowerOfTwo: i32) -> i32 = "Align";
            static fn Align_i64_i32_1(_cordl_size: i64, alignmentPowerOfTwo: i32) -> i64 = "Align";
            static fn Align_u64_u64_2(_cordl_size: u64, alignmentPowerOfTwo: u64) -> u64 = "Align";
            static fn AssumePositive(value: i32) -> i32;
            static fn CheckAllocator(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            static fn CheckCapacityInRange_i32_0(capacity: i32, maxCapacity: i32, length: i32) = "CheckCapacityInRange";
            static fn CheckCapacityInRange_i32_i32_1(capacity: i32, length: i32) = "CheckCapacityInRange";
            static fn CheckConvertArguments<T>(length: i32);
            static fn CheckIndexInRange(index: i32, length: i32);
            static fn CheckIntPositivePowerOfTwo(value: i32);
            static fn CheckIsUnmanaged<T>();
            static fn CheckReflectionDataCorrect<T>(reflectionData: crate::System::IntPtr);
            static fn CheckReflectionDataCorrectInternal<T>(reflectionData: crate::System::IntPtr, burstCompiled: __il::ByRefMut<bool>);
            static fn CheckUlongPositivePowerOfTwo(value: u64);
            static fn ConvertExistingDataToNativeArray<T>(dataPointer: __il::Gc<__il::Il2CppObject>, length: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, setTempMemoryHandle: bool) -> crate::Unity::Collections::NativeArray_1<T>;
            static fn ConvertExistingNativeListToNativeArray<T>(nativeList: __il::ByRefMut<crate::Unity::Collections::NativeList_1<T>>, length: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T>;
            static fn CreateNativeArray_Il2CppArray_AllocatorManager_AllocatorHandle3<T>(array: __il::Gc<__il::Il2CppArray<T>>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T> = "CreateNativeArray";
            static fn CreateNativeArray_Il2CppArray_ByRefMut4<T, U>(array: __il::Gc<__il::Il2CppArray<T>>, allocator: __il::ByRefMut<U>) -> crate::Unity::Collections::NativeArray_1<T> = "CreateNativeArray";
            static fn CreateNativeArray_NativeArray_1_AllocatorManager_AllocatorHandle2<T>(array: crate::Unity::Collections::NativeArray_1<T>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T> = "CreateNativeArray";
            static fn CreateNativeArray_i32_AllocatorManager_AllocatorHandle_NativeArrayOptions1<T>(length: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, options: crate::Unity::Collections::NativeArrayOptions) -> crate::Unity::Collections::NativeArray_1<T> = "CreateNativeArray";
            static fn CreateNativeArray_i32_ByRefMut_NativeArrayOptions0<T, U>(length: i32, allocator: __il::ByRefMut<U>, options: crate::Unity::Collections::NativeArrayOptions) -> crate::Unity::Collections::NativeArray_1<T> = "CreateNativeArray";
            static fn CreateNativeParallelMultiHashMap<TKey, TValue, U>(length: i32, allocator: __il::ByRefMut<U>) -> crate::Unity::Collections::NativeParallelMultiHashMap_2<TKey, TValue>;
            static fn Dispose<T>(nativeArray: crate::Unity::Collections::NativeArray_1<T>);
            static fn DisposeNativeArray<T>(nativeArray: crate::Unity::Collections::NativeArray_1<T>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            static fn Hash(ptr: __il::Gc<__il::Il2CppObject>, bytes: i32) -> u32;
            static fn IsAligned_Il2CppObject0(p: __il::Gc<__il::Il2CppObject>, alignmentPowerOfTwo: i32) -> bool = "IsAligned";
            static fn IsAligned_u64_1(offset: u64, alignmentPowerOfTwo: i32) -> bool = "IsAligned";
            static fn IsPowerOfTwo(value: i32) -> bool;
            static fn Log2Ceil(value: i32) -> i32;
            static fn Log2Floor(value: i32) -> i32;
            static fn ShouldDeallocate(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> bool;
            static fn WriteLayout(_cordl_type: __il::Gc<crate::System::Type>);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+CollectionHelper+DummyJob")]
cordl_type! {
    #[il2cpp("Unity.Collections", "CollectionHelper/DummyJob", feature = "Unity+Collections+CollectionHelper+DummyJob")]
    struct CollectionHelper_DummyJob, default = zeroed {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+CollectionHelper+LongDoubleUnion")]
cordl_type! {
    #[il2cpp("Unity.Collections", "CollectionHelper/LongDoubleUnion", feature = "Unity+Collections+CollectionHelper+LongDoubleUnion")]
    struct CollectionHelper_LongDoubleUnion, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            safe fn longValue, set_longValue: i64 = 0x0;
            safe fn doubleValue, set_doubleValue: f64 = 0x0;
        }
    }
}
