use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+JobParallelIndexListExtensions")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "JobParallelIndexListExtensions", feature = "Unity+Jobs+JobParallelIndexListExtensions")]
    class JobParallelIndexListExtensions: __il::Il2CppObject {
        methods {
            static fn ScheduleAppend<T>(jobData: T, indices: crate::Unity::Collections::NativeList_1<i32>, arrayLength: i32, innerloopBatchCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleFilter<T>(jobData: T, indices: crate::Unity::Collections::NativeList_1<i32>, innerloopBatchCount: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
        }
    }
}
