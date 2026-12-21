use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+JobProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "JobProcessor", feature = "UnityEngine+UIElements+UIR+JobProcessor")]
    class JobProcessor: __il::Il2CppObject {
        methods {
            static fn ScheduleConvertMeshJobs(buffer: crate::System::IntPtr, jobCount: i32) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleConvertMeshJobs_Injected(buffer: crate::System::IntPtr, jobCount: i32, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn ScheduleCopyMeshJobs(buffer: crate::System::IntPtr, jobCount: i32) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleCopyMeshJobs_Injected(buffer: crate::System::IntPtr, jobCount: i32, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn ScheduleNudgeJobs(buffer: crate::System::IntPtr, jobCount: i32) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleNudgeJobs_Injected(buffer: crate::System::IntPtr, jobCount: i32, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
        }
    }
}
