use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeRingQueue_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeRingQueue`1", feature = "Unity+Collections+NativeRingQueue_1")]
    struct NativeRingQueue_1<T> {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub m_RingQueue: __il::Gc<__il::Il2CppObject>,
        }
        consts {
            MaxCapacity: i32 = 2147483647i32;
        }
        methods {
            inst fn CheckRead();
            inst fn CheckWrite();
            inst fn Dequeue() -> T;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn Enqueue(value: T);
            inst fn TryDequeue(item: __il::ByRefMut<T>) -> bool;
            inst fn TryEnqueue(value: T) -> bool;
            inst fn _ctor(capacity: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, options: crate::Unity::Collections::NativeArrayOptions) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Length() -> i32;
        }
    }
}
