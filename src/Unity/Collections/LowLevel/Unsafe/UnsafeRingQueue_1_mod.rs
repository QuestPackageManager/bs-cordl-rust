use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeRingQueue_1")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeRingQueue`1", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeRingQueue_1")]
    struct UnsafeRingQueue_1<T> {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
            pub m_Capacity: i32,
            pub m_Filled: i32,
            pub m_Write: i32,
            pub m_Read: i32,
        }
        consts {
            MaxCapacity: i32 = 2147483647i32;
        }
        methods {
            static fn Alloc(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> __il::Gc<__il::Il2CppObject>;
            inst fn Dequeue() -> T;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn Enqueue(value: T);
            static fn Free(data: __il::Gc<__il::Il2CppObject>);
            static fn ThrowQueueEmpty();
            static fn ThrowQueueFull();
            inst fn TryDequeue(item: __il::ByRefMut<T>) -> bool;
            inst fn TryDequeueInternal(item: __il::ByRefMut<T>) -> bool;
            inst fn TryEnqueue(value: T) -> bool;
            inst fn TryEnqueueInternal(value: T) -> bool;
            inst fn _ctor_Il2CppObject_i32_0(ptr: __il::Gc<__il::Il2CppObject>, capacity: i32) = ".ctor";
            inst fn _ctor_i32_AllocatorManager_AllocatorHandle_NativeArrayOptions1(capacity: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, options: crate::Unity::Collections::NativeArrayOptions) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Length() -> i32;
        }
    }
}
