use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeQueue_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeQueue`1", feature = "Unity+Collections+NativeQueue_1")]
    struct NativeQueue_1<T> {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub m_Queue: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "Unity+Collections+NativeQueue_1+Enumerator")]
            pub Enumerator = crate::Unity::Collections::NativeQueue_1_Enumerator<T>;
            #[cfg(feature = "Unity+Collections+NativeQueue_1+ParallelWriter")]
            pub ParallelWriter = crate::Unity::Collections::NativeQueue_1_ParallelWriter<T>;
            #[cfg(feature = "Unity+Collections+NativeQueue_1+ReadOnly")]
            pub ReadOnly = crate::Unity::Collections::NativeQueue_1_ReadOnly<T>;
        }
        methods {
            inst fn AsParallelWriter() -> crate::Unity::Collections::NativeQueue_1_ParallelWriter<T>;
            inst fn AsReadOnly() -> crate::Unity::Collections::NativeQueue_1_ReadOnly<T>;
            inst fn CheckRead();
            inst fn CheckWrite();
            inst fn Clear();
            inst fn Dequeue() -> T;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn Enqueue(value: T);
            inst fn IsEmpty() -> bool;
            inst fn Peek() -> T;
            inst fn ToArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn TryDequeue(item: __il::ByRefMut<T>) -> bool;
            inst fn _ctor(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsCreated() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeQueue_1+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeQueue`1/Enumerator", feature = "Unity+Collections+NativeQueue_1+Enumerator")]
    struct NativeQueue_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Enumerator: crate::Unity::Collections::UnsafeQueue_1_Enumerator<T>,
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
#[cfg(feature = "cordl_class_Unity+Collections+NativeQueue_1+ParallelWriter")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeQueue`1/ParallelWriter", feature = "Unity+Collections+NativeQueue_1+ParallelWriter")]
    struct NativeQueue_1_ParallelWriter<T> {
        fields {
            pub unsafeWriter: crate::Unity::Collections::UnsafeQueue_1_ParallelWriter<T>,
        }
        methods {
            inst fn Enqueue_T0(value: T) = "Enqueue";
            inst fn Enqueue_i32_1(value: T, threadIndexOverride: i32) = "Enqueue";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeQueue_1+ReadOnly")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeQueue`1/ReadOnly", feature = "Unity+Collections+NativeQueue_1+ReadOnly")]
    struct NativeQueue_1_ReadOnly<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_ReadOnly: crate::Unity::Collections::UnsafeQueue_1_ReadOnly<T>,
        }
        methods {
            inst fn CheckRead();
            inst fn GetEnumerator() -> crate::Unity::Collections::NativeQueue_1_Enumerator<T>;
            inst fn IsEmpty() -> bool;
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(data: __il::ByRefMut<crate::Unity::Collections::NativeQueue_1<T>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_Item(index: i32) -> T;
        }
    }
}
