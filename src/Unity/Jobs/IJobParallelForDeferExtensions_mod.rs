use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+IJobParallelForDeferExtensions")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelForDeferExtensions", feature = "Unity+Jobs+IJobParallelForDeferExtensions")]
    class IJobParallelForDeferExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Jobs+IJobParallelForDeferExtensions+JobParallelForDeferProducer_1")]
            pub JobParallelForDeferProducer_1<T> = crate::Unity::Jobs::IJobParallelForDeferExtensions_JobParallelForDeferProducer_1<T>;
        }
        methods {
            static fn EarlyJobInit<T>();
            static fn ScheduleByRef_Il2CppObject1<T>(jobData: __il::ByRefMut<T>, forEachCount: __il::Gc<__il::Il2CppObject>, innerloopBatchCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "ScheduleByRef";
            static fn ScheduleByRef_NativeList_1_0<T, U>(jobData: __il::ByRefMut<T>, list: crate::Unity::Collections::NativeList_1<U>, innerloopBatchCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "ScheduleByRef";
            static fn ScheduleInternal<T>(jobData: __il::ByRefMut<T>, innerloopBatchCount: i32, forEachListPtr: __il::Gc<__il::Il2CppObject>, atomicSafetyHandlePtr: __il::Gc<__il::Il2CppObject>, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn Schedule_Il2CppObject1<T>(jobData: T, forEachCount: __il::Gc<__il::Il2CppObject>, innerloopBatchCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Schedule";
            static fn Schedule_NativeList_1_0<T, U>(jobData: T, list: crate::Unity::Collections::NativeList_1<U>, innerloopBatchCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Schedule";
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Jobs+IJobParallelForDeferExtensions+JobParallelForDeferProducer_1"
)]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelForDeferExtensions/JobParallelForDeferProducer`1", feature = "Unity+Jobs+IJobParallelForDeferExtensions+JobParallelForDeferProducer_1")]
    struct IJobParallelForDeferExtensions_JobParallelForDeferProducer_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "Unity+Jobs+IJobParallelForDeferExtensions+JobParallelForDeferProducer_1+ExecuteJobFunction")]
            pub ExecuteJobFunction = crate::Unity::Jobs::IJobParallelForDeferExtensions_JobParallelForDeferProducer_1_ExecuteJobFunction<T>;
        }
        methods {
            static fn Execute(jobData: __il::ByRefMut<T>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            static fn Initialize();
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Jobs+IJobParallelForDeferExtensions+JobParallelForDeferProducer_1+ExecuteJobFunction"
)]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelForDeferExtensions/JobParallelForDeferProducer`1/ExecuteJobFunction", feature = "Unity+Jobs+IJobParallelForDeferExtensions+JobParallelForDeferProducer_1+ExecuteJobFunction")]
    class IJobParallelForDeferExtensions_JobParallelForDeferProducer_1_ExecuteJobFunction<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(jobData: __il::ByRefMut<T>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(jobData: __il::ByRefMut<T>, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(jobData: __il::ByRefMut<T>, additionalPtr: crate::System::IntPtr, bufferRangePatchData: crate::System::IntPtr, ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
