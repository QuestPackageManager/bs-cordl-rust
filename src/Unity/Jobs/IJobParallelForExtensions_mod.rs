use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+IJobParallelForExtensions")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelForExtensions", feature = "Unity+Jobs+IJobParallelForExtensions")]
    class IJobParallelForExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Jobs+IJobParallelForExtensions+ParallelForJobStruct_1")]
            pub ParallelForJobStruct_1<T> = crate::Unity::Jobs::IJobParallelForExtensions_ParallelForJobStruct_1<T>;
        }
        methods {
            static fn EarlyJobInit<T>();
            static fn GetReflectionData<T>() -> crate::System::IntPtr;
            static fn Run<T>(jobData: T, arrayLength: i32);
            static fn Schedule<T>(jobData: T, arrayLength: i32, innerloopBatchCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Jobs+IJobParallelForExtensions+ParallelForJobStruct_1")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelForExtensions/ParallelForJobStruct`1", feature = "Unity+Jobs+IJobParallelForExtensions+ParallelForJobStruct_1")]
    struct IJobParallelForExtensions_ParallelForJobStruct_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "Unity+Jobs+IJobParallelForExtensions+ParallelForJobStruct_1+ExecuteJobFunction")]
            pub ExecuteJobFunction = crate::Unity::Jobs::IJobParallelForExtensions_ParallelForJobStruct_1_ExecuteJobFunction<T>;
        }
        methods {
            static fn Execute(jobData: __il::ByRefMut<T>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            static fn Initialize();
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Jobs+IJobParallelForExtensions+ParallelForJobStruct_1+ExecuteJobFunction"
)]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelForExtensions/ParallelForJobStruct`1/ExecuteJobFunction", feature = "Unity+Jobs+IJobParallelForExtensions+ParallelForJobStruct_1+ExecuteJobFunction")]
    class IJobParallelForExtensions_ParallelForJobStruct_1_ExecuteJobFunction<T>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(data: __il::ByRefMut<T>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
