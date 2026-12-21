use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+JobHandle")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "JobHandle", feature = "Unity+Jobs+JobHandle")]
    struct JobHandle {
        implements {
            crate::System::IEquatable_1<crate::Unity::Jobs::JobHandle>,
        }
        fields {
            pub jobGroup: u64,
            pub version: i32,
        }
        methods {
            static fn CombineDependenciesInternal2(job0: __il::ByRefMut<crate::Unity::Jobs::JobHandle>, job1: __il::ByRefMut<crate::Unity::Jobs::JobHandle>) -> crate::Unity::Jobs::JobHandle;
            static fn CombineDependenciesInternal2_Injected(job0: __il::ByRefMut<crate::Unity::Jobs::JobHandle>, job1: __il::ByRefMut<crate::Unity::Jobs::JobHandle>, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn CombineDependenciesInternalPtr(jobs: __il::Gc<__il::Il2CppObject>, count: i32) -> crate::Unity::Jobs::JobHandle;
            static fn CombineDependenciesInternalPtr_Injected(jobs: __il::Gc<__il::Il2CppObject>, count: i32, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn CombineDependencies_JobHandle_JobHandle0(job0: crate::Unity::Jobs::JobHandle, job1: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "CombineDependencies";
            static fn CombineDependencies_NativeArray_1_1(jobs: crate::Unity::Collections::NativeArray_1<crate::Unity::Jobs::JobHandle>) -> crate::Unity::Jobs::JobHandle = "CombineDependencies";
            static fn CombineDependencies_NativeSlice_1_2(jobs: crate::Unity::Collections::NativeSlice_1<crate::Unity::Jobs::JobHandle>) -> crate::Unity::Jobs::JobHandle = "CombineDependencies";
            inst fn Complete();
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_JobHandle0(other: crate::Unity::Jobs::JobHandle) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn ScheduleBatchedJobs();
            static fn ScheduleBatchedJobsAndComplete(job: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn ScheduleBatchedJobsAndIsCompleted(job: __il::ByRefMut<crate::Unity::Jobs::JobHandle>) -> bool;
            inst fn get_IsCompleted() -> bool;
            static fn op_Equality(a: crate::Unity::Jobs::JobHandle, b: crate::Unity::Jobs::JobHandle) -> bool;
        }
    }
}
