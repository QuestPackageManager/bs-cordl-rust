use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+IJobParallelForBatchExtensions")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelForBatchExtensions", feature = "Unity+Jobs+IJobParallelForBatchExtensions")]
    class IJobParallelForBatchExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Jobs+IJobParallelForBatchExtensions+JobParallelForBatchProducer_1")]
            pub JobParallelForBatchProducer_1<T> = crate::Unity::Jobs::IJobParallelForBatchExtensions_JobParallelForBatchProducer_1<T>;
        }
        methods {
            static fn EarlyJobInit<T>();
            static fn GetReflectionData<T>() -> crate::System::IntPtr;
            static fn Run<T>(jobData: T, arrayLength: i32, indicesPerJobCount: i32);
            static fn RunBatch<T>(jobData: T, arrayLength: i32);
            static fn RunBatchByRef<T>(jobData: __il::ByRefMut<T>, arrayLength: i32);
            static fn RunByRef<T>(jobData: __il::ByRefMut<T>, arrayLength: i32, indicesPerJobCount: i32);
            static fn Schedule<T>(jobData: T, arrayLength: i32, indicesPerJobCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleBatch<T>(jobData: T, arrayLength: i32, indicesPerJobCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleBatchByRef<T>(jobData: __il::ByRefMut<T>, arrayLength: i32, indicesPerJobCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleByRef<T>(jobData: __il::ByRefMut<T>, arrayLength: i32, indicesPerJobCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleParallel<T>(jobData: T, arrayLength: i32, indicesPerJobCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleParallelByRef<T>(jobData: __il::ByRefMut<T>, arrayLength: i32, indicesPerJobCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Jobs+IJobParallelForBatchExtensions+JobParallelForBatchProducer_1"
)]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelForBatchExtensions/JobParallelForBatchProducer`1", feature = "Unity+Jobs+IJobParallelForBatchExtensions+JobParallelForBatchProducer_1")]
    struct IJobParallelForBatchExtensions_JobParallelForBatchProducer_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "Unity+Jobs+IJobParallelForBatchExtensions+JobParallelForBatchProducer_1+ExecuteJobFunction")]
            pub ExecuteJobFunction = crate::Unity::Jobs::IJobParallelForBatchExtensions_JobParallelForBatchProducer_1_ExecuteJobFunction<T>;
        }
        methods {
            static fn Execute(jobData: __il::ByRefMut<T>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            static fn Initialize();
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Jobs+IJobParallelForBatchExtensions+JobParallelForBatchProducer_1+ExecuteJobFunction"
)]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelForBatchExtensions/JobParallelForBatchProducer`1/ExecuteJobFunction", feature = "Unity+Jobs+IJobParallelForBatchExtensions+JobParallelForBatchProducer_1+ExecuteJobFunction")]
    class IJobParallelForBatchExtensions_JobParallelForBatchProducer_1_ExecuteJobFunction<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(jobData: __il::ByRefMut<T>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(jobData: __il::ByRefMut<T>, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(jobData: __il::ByRefMut<T>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
