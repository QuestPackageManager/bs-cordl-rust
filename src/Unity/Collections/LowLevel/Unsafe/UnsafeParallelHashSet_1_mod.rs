use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashSet_1")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashSet`1", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashSet_1")]
    struct UnsafeParallelHashSet_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub m_Data: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2<T, bool>,
        }
        consts {
            MaxCapacity: i32 = 1073741823i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashSet_1+Enumerator")]
            pub Enumerator = crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashSet_1_Enumerator<T>;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashSet_1+ParallelWriter")]
            pub ParallelWriter = crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashSet_1_ParallelWriter<T>;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashSet_1+ReadOnly")]
            pub ReadOnly = crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashSet_1_ReadOnly<T>;
        }
        methods {
            inst fn Add(item: T) -> bool;
            inst fn AsParallelWriter() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashSet_1_ParallelWriter<T>;
            inst fn AsReadOnly() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashSet_1_ReadOnly<T>;
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn Count() -> i32;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn GetEnumerator() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashSet_1_Enumerator<T>;
            inst fn Remove(item: T) -> bool;
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToNativeArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn _ctor(capacity: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn set_Capacity(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashSet_1+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashSet`1/Enumerator", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashSet_1+Enumerator")]
    struct UnsafeParallelHashSet_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Enumerator: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMapDataEnumerator,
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
#[cfg(
    feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashSet_1+ParallelWriter"
)]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashSet`1/ParallelWriter", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashSet_1+ParallelWriter")]
    struct UnsafeParallelHashSet_1_ParallelWriter<T> {
        fields {
            pub m_Data: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2_ParallelWriter<T, bool>,
        }
        methods {
            inst fn Add_T0(item: T) -> bool = "Add";
            inst fn Add_i32_1(item: T, threadIndexOverride: i32) -> bool = "Add";
            inst fn get_Capacity() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashSet_1+ReadOnly")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashSet`1/ReadOnly", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashSet_1+ReadOnly")]
    struct UnsafeParallelHashSet_1_ReadOnly<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_Data: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2<T, bool>,
        }
        methods {
            inst fn Contains(item: T) -> bool;
            inst fn Count() -> i32;
            inst fn GetEnumerator() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashSet_1_Enumerator<T>;
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToNativeArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn _ctor(data: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashSet_1<T>>) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
        }
    }
}
