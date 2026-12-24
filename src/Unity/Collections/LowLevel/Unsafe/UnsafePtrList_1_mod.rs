use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafePtrList_1")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafePtrList`1", feature = "Unity+Collections+LowLevel+Unsafe+UnsafePtrList_1")]
    struct UnsafePtrList_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::System::IntPtr>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub m_length: i32,
            pub m_capacity: i32,
            pub Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
            pub padding: i32,
        }
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafePtrList_1+ParallelReader")]
            pub ParallelReader = crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1_ParallelReader<T>;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafePtrList_1+ParallelWriter")]
            pub ParallelWriter = crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1_ParallelWriter<T>;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafePtrList_1+ReadOnly")]
            pub ReadOnly = crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1_ReadOnly<T>;
        }
        methods {
            inst fn AddNoResize(value: __il::Gc<__il::Il2CppObject>);
            inst fn AddRangeNoResize_Il2CppObject_i32_0(ptr: __il::Gc<__il::Il2CppObject>, count: i32) = "AddRangeNoResize";
            inst fn AddRangeNoResize_UnsafePtrList_1_1(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1<T>) = "AddRangeNoResize";
            inst fn AddRange_Il2CppObject_i32_0(ptr: __il::Gc<__il::Il2CppObject>, length: i32) = "AddRange";
            inst fn AddRange_UnsafePtrList_1_1(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1<T>) = "AddRange";
            inst fn Add_ByRef0(value: __il::ByRef<crate::System::IntPtr>) = "Add";
            inst fn Add_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) = "Add";
            inst fn AsParallelReader() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1_ParallelReader<T>;
            inst fn AsParallelWriter() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1_ParallelWriter<T>;
            inst fn AsReadOnly() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1_ReadOnly<T>;
            inst fn Clear();
            inst fn Contains(ptr: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn Create_Il2CppObject_i32_0(ptr: __il::Gc<__il::Il2CppObject>, length: i32) -> __il::Gc<__il::Il2CppObject> = "Create";
            static fn Create_i32_AllocatorManager_AllocatorHandle_NativeArrayOptions1(initialCapacity: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, options: crate::Unity::Collections::NativeArrayOptions) -> __il::Gc<__il::Il2CppObject> = "Create";
            static fn Destroy(listData: __il::Gc<__il::Il2CppObject>);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn ElementAt(index: i32) -> __il::Gc<__il::Il2CppObject> as __il::ByRefMut<__il::Gc<__il::Il2CppObject>>;
            inst fn IndexOf(ptr: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn InsertRangeWithBeginEnd(begin: i32, end: i32);
            inst fn RemoveAt(index: i32);
            inst fn RemoveAtSwapBack(index: i32);
            inst fn RemoveRange(index: i32, count: i32);
            inst fn RemoveRangeSwapBack(index: i32, count: i32);
            inst fn Resize(length: i32, options: crate::Unity::Collections::NativeArrayOptions);
            inst fn SetCapacity(capacity: i32);
            inst fn System_Collections_Generic_IEnumerable_System_IntPtr__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::IntPtr>> = "System.Collections.Generic.IEnumerable<System.IntPtr>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TrimExcess();
            inst fn _ctor_Il2CppObject_i32_0(ptr: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
            inst fn _ctor_i32_AllocatorManager_AllocatorHandle_NativeArrayOptions1(initialCapacity: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, options: crate::Unity::Collections::NativeArrayOptions) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Length() -> i32;
            inst fn set_Capacity(value: i32);
            inst fn set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>);
            inst fn set_Length(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafePtrList_1+ParallelReader")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafePtrList`1/ParallelReader", feature = "Unity+Collections+LowLevel+Unsafe+UnsafePtrList_1+ParallelReader")]
    struct UnsafePtrList_1_ParallelReader<T> {
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub Length: i32,
        }
        methods {
            inst fn Contains(ptr: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn IndexOf(ptr: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn _ctor(ptr: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafePtrList_1+ParallelWriter")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafePtrList`1/ParallelWriter", feature = "Unity+Collections+LowLevel+Unsafe+UnsafePtrList_1+ParallelWriter")]
    struct UnsafePtrList_1_ParallelWriter<T> {
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub ListData: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn AddNoResize(value: __il::Gc<__il::Il2CppObject>);
            inst fn AddRangeNoResize_Il2CppObject_i32_0(ptr: __il::Gc<__il::Il2CppObject>, count: i32) = "AddRangeNoResize";
            inst fn AddRangeNoResize_UnsafePtrList_1_1(list: crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1<T>) = "AddRangeNoResize";
            inst fn _ctor(ptr: __il::Gc<__il::Il2CppObject>, listData: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafePtrList_1+ReadOnly")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafePtrList`1/ReadOnly", feature = "Unity+Collections+LowLevel+Unsafe+UnsafePtrList_1+ReadOnly")]
    struct UnsafePtrList_1_ReadOnly<T> {
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub Length: i32,
        }
        methods {
            inst fn Contains(ptr: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn IndexOf(ptr: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn _ctor(ptr: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
        }
    }
}
