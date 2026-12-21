use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+JobManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "JobManager", feature = "UnityEngine+UIElements+UIR+JobManager")]
    class JobManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_NudgeJobs: __il::Gc<crate::UnityEngine::UIElements::UIR::NativePagedList_1<crate::UnityEngine::UIElements::UIR::NudgeJobData>>,
            pub m_ConvertMeshJobs: __il::Gc<crate::UnityEngine::UIElements::UIR::NativePagedList_1<crate::UnityEngine::UIElements::UIR::ConvertMeshJobData>>,
            pub m_CopyMeshJobs: __il::Gc<crate::UnityEngine::UIElements::UIR::NativePagedList_1<crate::UnityEngine::UIElements::UIR::CopyMeshJobData>>,
            pub m_JobMerger: __il::Gc<crate::UnityEngine::UIElements::UIR::JobMerger>,
            pub _disposed_k__BackingField: bool,
        }
        consts {
            k_JobManagerName: &'static str = "Renderer.JobManager";
        }
        methods {
            inst fn Add_ByRefMut0(job: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::NudgeJobData>) = "Add";
            inst fn Add_ByRefMut1(job: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ConvertMeshJobData>) = "Add";
            inst fn Add_ByRefMut2(job: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::CopyMeshJobData>) = "Add";
            inst fn CompleteConvertMeshJobs();
            inst fn CompleteCopyMeshJobs();
            inst fn CompleteNudgeJobs();
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
