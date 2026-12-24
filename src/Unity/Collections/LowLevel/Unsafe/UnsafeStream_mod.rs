use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeStream")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeStream", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStream")]
    struct UnsafeStream {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub m_BlockData: crate::Unity::Collections::AllocatorManager_Block,
        }
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStream+ConstructJob")]
            pub ConstructJob = crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream_ConstructJob;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStream+ConstructJobList")]
            pub ConstructJobList = crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream_ConstructJobList;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStream+DisposeJob")]
            pub DisposeJob = crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream_DisposeJob;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStream+Reader")]
            pub Reader = crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream_Reader;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStream+Writer")]
            pub Writer = crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream_Writer;
        }
        methods {
            static fn AllocateBlock(stream: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            inst fn AllocateForEach(forEachCount: i32);
            inst fn AsReader() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream_Reader;
            inst fn AsWriter() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream_Writer;
            inst fn Count() -> i32;
            inst fn Deallocate();
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn IsEmpty() -> bool;
            static fn ScheduleConstruct_NativeArray_1_1(stream: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream>, bufferCount: crate::Unity::Collections::NativeArray_1<i32>, dependency: crate::Unity::Jobs::JobHandle, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Jobs::JobHandle = "ScheduleConstruct";
            static fn ScheduleConstruct_NativeList_1_0<T>(stream: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream>, bufferCount: crate::Unity::Collections::NativeList_1<T>, dependency: crate::Unity::Jobs::JobHandle, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Jobs::JobHandle = "ScheduleConstruct";
            inst fn ToNativeArray<T>(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn _ctor(bufferCount: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_ForEachCount() -> i32;
            inst fn get_IsCreated() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeStream+ConstructJob")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeStream/ConstructJob", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStream+ConstructJob")]
    struct UnsafeStream_ConstructJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Container: crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream,
            pub Length: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeStream+ConstructJobList")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeStream/ConstructJobList", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStream+ConstructJobList")]
    struct UnsafeStream_ConstructJobList {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Container: crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream,
            pub List: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeStream+DisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeStream/DisposeJob", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStream+DisposeJob")]
    struct UnsafeStream_DisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Container: crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeStream+Reader")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeStream/Reader", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStream+Reader")]
    struct UnsafeStream_Reader {
        fields {
            pub m_BlockData: crate::Unity::Collections::AllocatorManager_Block,
            pub m_CurrentBlock: __il::Gc<__il::Il2CppObject>,
            pub m_CurrentPtr: __il::Gc<__il::Il2CppObject>,
            pub m_CurrentBlockEnd: __il::Gc<__il::Il2CppObject>,
            pub m_RemainingItemCount: i32,
            pub m_LastBlockSize: i32,
        }
        methods {
            inst fn BeginForEachIndex(foreachIndex: i32) -> i32;
            inst fn Count() -> i32;
            inst fn EndForEachIndex();
            inst fn Peek<T>() -> T as __il::ByRefMut<T>;
            inst fn Read<T>() -> T as __il::ByRefMut<T>;
            inst fn ReadUnsafePtr(_cordl_size: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor(stream: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream>) = ".ctor";
            inst fn get_ForEachCount() -> i32;
            inst fn get_RemainingItemCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeStream+Writer")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeStream/Writer", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStream+Writer")]
    struct UnsafeStream_Writer {
        fields {
            pub m_BlockData: crate::Unity::Collections::AllocatorManager_Block,
            pub m_CurrentBlock: __il::Gc<__il::Il2CppObject>,
            pub m_CurrentPtr: __il::Gc<__il::Il2CppObject>,
            pub m_CurrentBlockEnd: __il::Gc<__il::Il2CppObject>,
            pub m_ForeachIndex: i32,
            pub m_ElementCount: i32,
            pub m_FirstBlock: __il::Gc<__il::Il2CppObject>,
            pub m_FirstOffset: i32,
            pub m_NumberOfBlocks: i32,
            pub m_ThreadIndex: i32,
        }
        methods {
            inst fn Allocate_0<T>() -> T as __il::ByRefMut<T> = "Allocate";
            inst fn Allocate_i32_1(_cordl_size: i32) -> __il::Gc<__il::Il2CppObject> = "Allocate";
            inst fn BeginForEachIndex(foreachIndex: i32);
            inst fn EndForEachIndex();
            inst fn Write<T>(value: T);
            inst fn _ctor(stream: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream>) = ".ctor";
            inst fn get_ForEachCount() -> i32;
        }
    }
}
