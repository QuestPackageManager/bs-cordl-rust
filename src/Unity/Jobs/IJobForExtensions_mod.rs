use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+IJobForExtensions")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobForExtensions", feature = "Unity+Jobs+IJobForExtensions")]
    class IJobForExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Jobs+IJobForExtensions+ForJobStruct_1")]
            pub ForJobStruct_1<T> = crate::Unity::Jobs::IJobForExtensions_ForJobStruct_1<T>;
        }
        methods {
            static fn EarlyJobInit<T>();
            static fn GetReflectionData<T>() -> crate::System::IntPtr;
            static fn ScheduleParallel<T>(jobData: T, arrayLength: i32, innerloopBatchCount: i32, dependency: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleParallelByRef<T>(jobData: __il::ByRefMut<T>, arrayLength: i32, innerloopBatchCount: i32, dependency: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Jobs+IJobForExtensions+ForJobStruct_1")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobForExtensions/ForJobStruct`1", feature = "Unity+Jobs+IJobForExtensions+ForJobStruct_1")]
    struct IJobForExtensions_ForJobStruct_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "Unity+Jobs+IJobForExtensions+ForJobStruct_1+ExecuteJobFunction")]
            pub ExecuteJobFunction = crate::Unity::Jobs::IJobForExtensions_ForJobStruct_1_ExecuteJobFunction<T>;
        }
        methods {
            static fn Execute(jobData: __il::ByRefMut<T>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            static fn Initialize();
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Jobs+IJobForExtensions+ForJobStruct_1+ExecuteJobFunction")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobForExtensions/ForJobStruct`1/ExecuteJobFunction", feature = "Unity+Jobs+IJobForExtensions+ForJobStruct_1+ExecuteJobFunction")]
    class IJobForExtensions_ForJobStruct_1_ExecuteJobFunction<T>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(data: __il::ByRefMut<T>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
