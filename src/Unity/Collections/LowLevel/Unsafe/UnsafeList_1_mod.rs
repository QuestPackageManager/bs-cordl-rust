use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeList_1")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeList`1", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeList_1")]
    struct UnsafeList_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
            crate::Unity::Collections::IIndexable_1<T>,
            crate::Unity::Collections::INativeDisposable,
            crate::Unity::Collections::INativeList_1<T>,
        }
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub m_length: i32,
            pub m_capacity: i32,
            pub Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
            pub padding: i32,
        }
        consts {
            MaxCapacity: i32 = 2147483647i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeList_1+Enumerator")]
            pub Enumerator = crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_Enumerator<T>;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeList_1+ParallelReader")]
            pub ParallelReader = crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_ParallelReader<T>;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeList_1+ParallelWriter")]
            pub ParallelWriter = crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_ParallelWriter<T>;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeList_1+ReadOnly")]
            pub ReadOnly = crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_ReadOnly<T>;
        }
        methods {
            inst fn Add(value: __il::ByRef<T>);
            inst fn AddNoResize(value: T);
            inst fn AddRangeNoResize_Il2CppObject_i32_0(ptr: __il::Gc<__il::Il2CppObject>, count: i32) = "AddRangeNoResize";
            inst fn AddRangeNoResize_UnsafeList_1_1(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>) = "AddRangeNoResize";
            inst fn AddRange_Il2CppObject_i32_0(ptr: __il::Gc<__il::Il2CppObject>, count: i32) = "AddRange";
            inst fn AddRange_UnsafeList_1_1(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>) = "AddRange";
            inst fn AddReplicate(value: __il::ByRef<T>, count: i32);
            inst fn AsParallelReader() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_ParallelReader<T>;
            inst fn AsParallelWriter() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_ParallelWriter<T>;
            inst fn AsReadOnly() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_ReadOnly<T>;
            inst fn CheckBeginEnd(begin: i32, end: i32);
            inst fn CheckBeginEndNoLength(begin: i32, end: i32);
            inst fn CheckIndexCount(index: i32, count: i32);
            inst fn CheckNoResizeHasEnoughCapacity_i32_0(length: i32) = "CheckNoResizeHasEnoughCapacity";
            inst fn CheckNoResizeHasEnoughCapacity_i32_1(length: i32, index: i32) = "CheckNoResizeHasEnoughCapacity";
            static fn CheckNull(listData: __il::Gc<__il::Il2CppObject>);
            static fn CheckResize(currentLength: i32, numElements: i32, maxCapacity: i32);
            inst fn Clear();
            inst fn CopyFrom_ByRef0(other: __il::ByRef<crate::Unity::Collections::NativeArray_1<T>>) = "CopyFrom";
            inst fn CopyFrom_ByRef1(other: __il::ByRef<crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>>) = "CopyFrom";
            static fn Create_AllocatorManager_AllocatorHandle1(initialCapacity: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, options: crate::Unity::Collections::NativeArrayOptions) -> __il::Gc<__il::Il2CppObject> = "Create";
            static fn Create_ByRefMut0<U>(initialCapacity: i32, allocator: __il::ByRefMut<U>, options: crate::Unity::Collections::NativeArrayOptions) -> __il::Gc<__il::Il2CppObject> = "Create";
            static fn Destroy_ByRefMut0<U>(listData: __il::Gc<__il::Il2CppObject>, allocator: __il::ByRefMut<U>) = "Destroy";
            static fn Destroy_Il2CppObject1(listData: __il::Gc<__il::Il2CppObject>) = "Destroy";
            inst fn Dispose_1() = "Dispose";
            inst fn Dispose_ByRefMut0<U>(allocator: __il::ByRefMut<U>) = "Dispose";
            inst fn Dispose_JobHandle2(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn ElementAt(index: i32) -> T as __il::ByRefMut<T>;
            inst fn GetEnumerator() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_Enumerator<T>;
            inst fn InsertRange(index: i32, count: i32);
            inst fn InsertRangeWithBeginEnd(begin: i32, end: i32);
            inst fn RemoveAt(index: i32);
            inst fn RemoveAtSwapBack(index: i32);
            inst fn RemoveRange(index: i32, count: i32);
            inst fn RemoveRangeSwapBack(index: i32, count: i32);
            inst fn Resize(length: i32, options: crate::Unity::Collections::NativeArrayOptions);
            inst fn ResizeExact_ByRefMut_i32_0<U>(allocator: __il::ByRefMut<U>, newCapacity: i32) = "ResizeExact";
            inst fn ResizeExact_i32_1(capacity: i32) = "ResizeExact";
            inst fn SetCapacity_ByRefMut_i32_0<U>(allocator: __il::ByRefMut<U>, capacity: i32) = "SetCapacity";
            inst fn SetCapacity_i32_1(capacity: i32) = "SetCapacity";
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TrimExcess();
            inst fn _ctor_Il2CppObject_i32_0(ptr: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
            inst fn _ctor_i32_AllocatorManager_AllocatorHandle_NativeArrayOptions1(initialCapacity: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, options: crate::Unity::Collections::NativeArrayOptions) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> T;
            inst fn get_Length() -> i32;
            inst fn set_Capacity(value: i32);
            inst fn set_Item(index: i32, value: T);
            inst fn set_Length(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeList_1+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeList`1/Enumerator", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeList_1+Enumerator")]
    struct UnsafeList_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: __il::Gc<__il::Il2CppObject>,
            pub m_Length: i32,
            pub m_Index: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn get_Current() -> T;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeList_1+ParallelReader")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeList`1/ParallelReader", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeList_1+ParallelReader")]
    struct UnsafeList_1_ParallelReader<T> {
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub Length: i32,
        }
        methods {
            inst fn _ctor(ptr: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeList_1+ParallelWriter")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeList`1/ParallelWriter", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeList_1+ParallelWriter")]
    struct UnsafeList_1_ParallelWriter<T> {
        fields {
            pub ListData: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn AddNoResize(value: T);
            inst fn AddRangeNoResize_Il2CppObject_i32_0(ptr: __il::Gc<__il::Il2CppObject>, count: i32) = "AddRangeNoResize";
            inst fn AddRangeNoResize_UnsafeList_1_1(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>) = "AddRangeNoResize";
            inst fn _ctor(listData: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Ptr() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeList_1+ReadOnly")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeList`1/ReadOnly", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeList_1+ReadOnly")]
    struct UnsafeList_1_ReadOnly<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub Length: i32,
        }
        methods {
            inst fn GetEnumerator() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1_Enumerator<T>;
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(ptr: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
        }
    }
}
