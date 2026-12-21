use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+UnsafeQueue_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UnsafeQueue`1", feature = "Unity+Collections+UnsafeQueue_1")]
    struct UnsafeQueue_1<T> {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_QueuePool: __il::Gc<__il::Il2CppObject>,
            pub m_AllocatorLabel: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        types {
            #[cfg(feature = "Unity+Collections+UnsafeQueue_1+Enumerator")]
            pub Enumerator = crate::Unity::Collections::UnsafeQueue_1_Enumerator<T>;
            #[cfg(feature = "Unity+Collections+UnsafeQueue_1+ParallelWriter")]
            pub ParallelWriter = crate::Unity::Collections::UnsafeQueue_1_ParallelWriter<T>;
            #[cfg(feature = "Unity+Collections+UnsafeQueue_1+ReadOnly")]
            pub ReadOnly = crate::Unity::Collections::UnsafeQueue_1_ReadOnly<T>;
        }
        methods {
            static fn Alloc(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> __il::Gc<__il::Il2CppObject>;
            inst fn AsParallelWriter() -> crate::Unity::Collections::UnsafeQueue_1_ParallelWriter<T>;
            inst fn AsReadOnly() -> crate::Unity::Collections::UnsafeQueue_1_ReadOnly<T>;
            inst fn CheckNotEmpty();
            inst fn Clear();
            inst fn Dequeue() -> T;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn Enqueue(value: T);
            static fn Free(data: __il::Gc<__il::Il2CppObject>);
            inst fn IsEmpty() -> bool;
            inst fn Peek() -> T;
            static fn ThrowEmpty();
            inst fn ToArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn TryDequeue(item: __il::ByRefMut<T>) -> bool;
            inst fn _ctor(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsCreated() -> bool;
            static fn get_MemoryBlockSize() -> i32;
            static fn get_PersistentMemoryBlockCount() -> i32;
            static fn set_PersistentMemoryBlockCount(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+UnsafeQueue_1+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UnsafeQueue`1/Enumerator", feature = "Unity+Collections+UnsafeQueue_1+Enumerator")]
    struct UnsafeQueue_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_FirstBlock: __il::Gc<__il::Il2CppObject>,
            pub m_Block: __il::Gc<__il::Il2CppObject>,
            pub m_Index: i32,
            pub value: T,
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
#[cfg(feature = "cordl_class_Unity+Collections+UnsafeQueue_1+ParallelWriter")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UnsafeQueue`1/ParallelWriter", feature = "Unity+Collections+UnsafeQueue_1+ParallelWriter")]
    struct UnsafeQueue_1_ParallelWriter<T> {
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_QueuePool: __il::Gc<__il::Il2CppObject>,
            pub m_ThreadIndex: i32,
        }
        methods {
            inst fn Enqueue_T0(value: T) = "Enqueue";
            inst fn Enqueue_i32_1(value: T, threadIndexOverride: i32) = "Enqueue";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+UnsafeQueue_1+ReadOnly")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UnsafeQueue`1/ReadOnly", feature = "Unity+Collections+UnsafeQueue_1+ReadOnly")]
    struct UnsafeQueue_1_ReadOnly<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn GetEnumerator() -> crate::Unity::Collections::UnsafeQueue_1_Enumerator<T>;
            inst fn IsEmpty() -> bool;
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ThrowIndexOutOfRangeException(index: i32);
            inst fn TryGetValue(index: i32, item: __il::ByRefMut<T>) -> bool;
            inst fn _ctor(data: __il::ByRefMut<crate::Unity::Collections::UnsafeQueue_1<T>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_Item(index: i32) -> T;
        }
    }
}
