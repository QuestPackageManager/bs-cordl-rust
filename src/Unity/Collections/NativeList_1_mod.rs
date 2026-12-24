use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeList_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeList`1", feature = "Unity+Collections+NativeList_1")]
    struct NativeList_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
            crate::Unity::Collections::IIndexable_1<T>,
            crate::Unity::Collections::INativeDisposable,
            crate::Unity::Collections::INativeList_1<T>,
        }
        fields {
            pub m_ListData: __il::Gc<__il::Il2CppObject>,
        }
        consts {
            MaxCapacity: i32 = 2147483647i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+NativeList_1+ParallelWriter")]
            pub ParallelWriter = crate::Unity::Collections::NativeList_1_ParallelWriter<T>;
        }
        methods {
            inst fn Add(value: __il::ByRef<T>);
            inst fn AddNoResize(value: T);
            inst fn AddRangeNoResize_Il2CppObject_i32_0(ptr: __il::Gc<__il::Il2CppObject>, count: i32) = "AddRangeNoResize";
            inst fn AddRangeNoResize_NativeList_1_1(list: crate::Unity::Collections::NativeList_1<T>) = "AddRangeNoResize";
            inst fn AddRange_Il2CppObject_i32_1(ptr: __il::Gc<__il::Il2CppObject>, count: i32) = "AddRange";
            inst fn AddRange_NativeArray_1_0(array: crate::Unity::Collections::NativeArray_1<T>) = "AddRange";
            inst fn AddReplicate(value: __il::ByRef<T>, count: i32);
            inst fn AsArray() -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn AsDeferredJobArray() -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn AsParallelReader() -> crate::Unity::Collections::NativeArray_1_ReadOnly<T>;
            inst fn AsParallelWriter() -> crate::Unity::Collections::NativeList_1_ParallelWriter<T>;
            inst fn AsReadOnly() -> crate::Unity::Collections::NativeArray_1_ReadOnly<T>;
            static fn CheckArgPositive(value: i32);
            inst fn CheckHandleMatches(handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            static fn CheckIndexInRange(value: i32, length: i32);
            static fn CheckInitialCapacity(initialCapacity: i32);
            static fn CheckSufficientCapacity(capacity: i32, length: i32);
            inst fn Clear();
            inst fn CopyFrom_ByRef0(other: __il::ByRef<crate::Unity::Collections::NativeArray_1<T>>) = "CopyFrom";
            inst fn CopyFrom_ByRef1(other: __il::ByRef<crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>>) = "CopyFrom";
            inst fn CopyFrom_ByRef2(other: __il::ByRef<crate::Unity::Collections::NativeList_1<T>>) = "CopyFrom";
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_ByRefMut1<U>(allocator: __il::ByRefMut<U>) = "Dispose";
            inst fn Dispose_JobHandle2(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn ElementAt(index: i32) -> T as __il::ByRefMut<T>;
            inst fn GetEnumerator() -> crate::Unity::Collections::NativeArray_1_Enumerator<T>;
            inst fn GetUnsafeList() -> __il::Gc<__il::Il2CppObject>;
            inst fn Initialize<U>(initialCapacity: i32, allocator: __il::ByRefMut<U>);
            inst fn InsertRange(index: i32, count: i32);
            inst fn InsertRangeWithBeginEnd(begin: i32, end: i32);
            inst fn RemoveAt(index: i32);
            inst fn RemoveAtSwapBack(index: i32);
            inst fn RemoveRange(index: i32, count: i32);
            inst fn RemoveRangeSwapBack(index: i32, count: i32);
            inst fn Resize(length: i32, options: crate::Unity::Collections::NativeArrayOptions);
            inst fn ResizeUninitialized(length: i32);
            inst fn SetCapacity(capacity: i32);
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn TrimExcess();
            static fn _New<U>(initialCapacity: i32, allocator: __il::ByRefMut<U>) -> crate::Unity::Collections::NativeList_1<T> = "New";
            inst fn _ctor_AllocatorManager_AllocatorHandle0(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn _ctor_i32_AllocatorManager_AllocatorHandle1(initialCapacity: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> T;
            inst fn get_Length() -> i32;
            static fn op_Implicit(nativeList: crate::Unity::Collections::NativeList_1<T>) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn set_Capacity(value: i32);
            inst fn set_Item(index: i32, value: T);
            inst fn set_Length(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeList_1+ParallelWriter")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeList`1/ParallelWriter", feature = "Unity+Collections+NativeList_1+ParallelWriter")]
    struct NativeList_1_ParallelWriter<T> {
        fields {
            pub ListData: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn AddNoResize(value: T);
            inst fn AddRangeNoResize_Il2CppObject_i32_0(ptr: __il::Gc<__il::Il2CppObject>, count: i32) = "AddRangeNoResize";
            inst fn AddRangeNoResize_NativeList_1_2(list: crate::Unity::Collections::NativeList_1<T>) = "AddRangeNoResize";
            inst fn AddRangeNoResize_UnsafeList_1_1(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>) = "AddRangeNoResize";
            inst fn _ctor(listData: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Ptr() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
