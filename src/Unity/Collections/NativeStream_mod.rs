use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeStream")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeStream", feature = "Unity+Collections+NativeStream")]
    struct NativeStream {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub m_Stream: crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream,
        }
        types {
            #[cfg(feature = "Unity+Collections+NativeStream+ConstructJob")]
            pub ConstructJob = crate::Unity::Collections::NativeStream_ConstructJob;
            #[cfg(feature = "Unity+Collections+NativeStream+ConstructJobList")]
            pub ConstructJobList = crate::Unity::Collections::NativeStream_ConstructJobList;
            #[cfg(feature = "Unity+Collections+NativeStream+Reader")]
            pub Reader = crate::Unity::Collections::NativeStream_Reader;
            #[cfg(feature = "Unity+Collections+NativeStream+Writer")]
            pub Writer = crate::Unity::Collections::NativeStream_Writer;
        }
        methods {
            static fn AllocateBlock(stream: __il::ByRefMut<crate::Unity::Collections::NativeStream>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            inst fn AllocateForEach(forEachCount: i32);
            inst fn AsReader() -> crate::Unity::Collections::NativeStream_Reader;
            inst fn AsWriter() -> crate::Unity::Collections::NativeStream_Writer;
            static fn CheckForEachCountGreaterThanZero(forEachCount: i32);
            inst fn CheckRead();
            inst fn Count() -> i32;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn IsEmpty() -> bool;
            static fn ScheduleConstruct_NativeArray_1_1(stream: __il::ByRefMut<crate::Unity::Collections::NativeStream>, bufferCount: crate::Unity::Collections::NativeArray_1<i32>, dependency: crate::Unity::Jobs::JobHandle, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Jobs::JobHandle = "ScheduleConstruct";
            static fn ScheduleConstruct_NativeList_1_0<T>(stream: __il::ByRefMut<crate::Unity::Collections::NativeStream>, bufferCount: crate::Unity::Collections::NativeList_1<T>, dependency: crate::Unity::Jobs::JobHandle, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Jobs::JobHandle = "ScheduleConstruct";
            inst fn ToNativeArray<T>(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn _ctor(bufferCount: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_ForEachCount() -> i32;
            inst fn get_IsCreated() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeStream+ConstructJob")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeStream/ConstructJob", feature = "Unity+Collections+NativeStream+ConstructJob")]
    struct NativeStream_ConstructJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Container: crate::Unity::Collections::NativeStream,
            pub Length: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeStream+ConstructJobList")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeStream/ConstructJobList", feature = "Unity+Collections+NativeStream+ConstructJobList")]
    struct NativeStream_ConstructJobList {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Container: crate::Unity::Collections::NativeStream,
            pub List: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeStream+Reader")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeStream/Reader", feature = "Unity+Collections+NativeStream+Reader")]
    struct NativeStream_Reader {
        fields {
            pub m_Reader: crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream_Reader,
        }
        methods {
            inst fn BeginForEachIndex(foreachIndex: i32) -> i32;
            inst fn CheckBeginForEachIndex(forEachIndex: i32);
            inst fn CheckEndForEachIndex();
            inst fn CheckNotReadingOutOfBounds(_cordl_size: i32);
            inst fn CheckRead();
            inst fn CheckReadSize(_cordl_size: i32);
            inst fn Count() -> i32;
            inst fn EndForEachIndex();
            inst fn Peek<T>() -> T as __il::ByRefMut<T>;
            inst fn Read<T>() -> T as __il::ByRefMut<T>;
            inst fn ReadUnsafePtr(_cordl_size: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor(stream: __il::ByRefMut<crate::Unity::Collections::NativeStream>) = ".ctor";
            inst fn get_ForEachCount() -> i32;
            inst fn get_RemainingItemCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeStream+Writer")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeStream/Writer", feature = "Unity+Collections+NativeStream+Writer")]
    struct NativeStream_Writer {
        fields {
            pub m_Writer: crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream_Writer,
        }
        methods {
            inst fn Allocate_0<T>() -> T as __il::ByRefMut<T> = "Allocate";
            inst fn Allocate_i32_1(_cordl_size: i32) -> __il::Gc<__il::Il2CppObject> = "Allocate";
            inst fn BeginForEachIndex(foreachIndex: i32);
            inst fn CheckAllocateSize(_cordl_size: i32);
            inst fn CheckBeginForEachIndex(foreachIndex: i32);
            inst fn CheckEndForEachIndex();
            inst fn EndForEachIndex();
            inst fn PatchMinMaxRange(foreEachIndex: i32);
            inst fn Write<T>(value: T);
            inst fn _ctor(stream: __il::ByRefMut<crate::Unity::Collections::NativeStream>) = ".ctor";
            inst fn get_ForEachCount() -> i32;
        }
    }
}
