use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+JobMerger")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "JobMerger", feature = "UnityEngine+UIElements+UIR+JobMerger")]
    class JobMerger: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Jobs: crate::Unity::Collections::NativeArray_1<crate::Unity::Jobs::JobHandle>,
            pub m_JobCount: i32,
            pub _disposed_k__BackingField: bool,
        }
        methods {
            inst fn Add(job: crate::Unity::Jobs::JobHandle);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn MergeAndReset() -> crate::Unity::Jobs::JobHandle;
            ctor fn New(capacity: i32);
            inst fn _ctor(capacity: i32) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
