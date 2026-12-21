use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+LowLevel+Unsafe+JobsUtility")]
cordl_type! {
    #[il2cpp("Unity.Jobs.LowLevel.Unsafe", "JobsUtility", feature = "Unity+Jobs+LowLevel+Unsafe+JobsUtility")]
    class JobsUtility: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Jobs+LowLevel+Unsafe+JobsUtility+JobScheduleParameters")]
            pub JobScheduleParameters = crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters;
            #[cfg(feature = "Unity+Jobs+LowLevel+Unsafe+JobsUtility+PanicFunction_")]
            pub PanicFunction_ = crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_PanicFunction_;
        }
        methods {
            static fn CreateJobReflectionData_Il2CppObject_Il2CppObject1(_cordl_type: __il::Gc<crate::System::Type>, managedJobFunction0: __il::Gc<__il::Il2CppObject>, managedJobFunction1: __il::Gc<__il::Il2CppObject>, managedJobFunction2: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr = "CreateJobReflectionData";
            static fn CreateJobReflectionData_Type2(wrapperJobType: __il::Gc<crate::System::Type>, userJobType: __il::Gc<crate::System::Type>, managedJobFunction0: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr = "CreateJobReflectionData";
            static fn CreateJobReflectionData_Type_Il2CppObject_Il2CppObject0(wrapperJobType: __il::Gc<crate::System::Type>, userJobType: __il::Gc<crate::System::Type>, managedJobFunction0: __il::Gc<__il::Il2CppObject>, managedJobFunction1: __il::Gc<__il::Il2CppObject>, managedJobFunction2: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr = "CreateJobReflectionData";
            static fn GetJobQueueWorkerThreadCount() -> i32;
            static fn GetJobRange(ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32, beginIndex: __il::ByRefMut<i32>, endIndex: __il::ByRefMut<i32>);
            static fn GetWorkStealingRange(ranges: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>, jobIndex: i32, beginIndex: __il::ByRefMut<i32>, endIndex: __il::ByRefMut<i32>) -> bool;
            static fn InvokePanicFunction();
            static fn Schedule(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleParallelFor(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, arrayLength: i32, innerloopBatchCount: i32) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleParallelForDeferArraySize(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, innerloopBatchCount: i32, listData: __il::Gc<__il::Il2CppObject>, listDataAtomicSafetyHandle: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleParallelForDeferArraySize_Injected(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, innerloopBatchCount: i32, listData: __il::Gc<__il::Il2CppObject>, listDataAtomicSafetyHandle: __il::Gc<__il::Il2CppObject>, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn ScheduleParallelForTransform(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, transfromAccesssArray: crate::System::IntPtr) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleParallelForTransformReadOnly(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, transfromAccesssArray: crate::System::IntPtr, innerloopBatchCount: i32) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleParallelForTransformReadOnly_Injected(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, transfromAccesssArray: crate::System::IntPtr, innerloopBatchCount: i32, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn ScheduleParallelForTransform_Injected(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, transfromAccesssArray: crate::System::IntPtr, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn ScheduleParallelFor_Injected(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, arrayLength: i32, innerloopBatchCount: i32, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn Schedule_Injected(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn get_IsExecutingJob() -> bool;
            static fn get_JobWorkerCount() -> i32;
            static fn get_ThreadIndex() -> i32;
            static fn get_ThreadIndexCount() -> i32;
            static fn set_JobCompilerEnabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Jobs+LowLevel+Unsafe+JobsUtility+JobScheduleParameters")]
cordl_type! {
    #[il2cpp("Unity.Jobs.LowLevel.Unsafe", "JobsUtility/JobScheduleParameters", feature = "Unity+Jobs+LowLevel+Unsafe+JobsUtility+JobScheduleParameters")]
    struct JobsUtility_JobScheduleParameters {
        fields {
            pub Dependency: crate::Unity::Jobs::JobHandle,
            pub ScheduleMode: i32,
            pub ReflectionData: crate::System::IntPtr,
            pub JobDataPtr: crate::System::IntPtr,
        }
        methods {
            inst fn _ctor(i_jobData: __il::Gc<__il::Il2CppObject>, i_reflectionData: crate::System::IntPtr, i_dependency: crate::Unity::Jobs::JobHandle, i_scheduleMode: crate::Unity::Jobs::LowLevel::Unsafe::ScheduleMode) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Jobs+LowLevel+Unsafe+JobsUtility+PanicFunction_")]
cordl_type! {
    #[il2cpp("Unity.Jobs.LowLevel.Unsafe", "JobsUtility/PanicFunction_", feature = "Unity+Jobs+LowLevel+Unsafe+JobsUtility+PanicFunction_")]
    class JobsUtility_PanicFunction_: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
