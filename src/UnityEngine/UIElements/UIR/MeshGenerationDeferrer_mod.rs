use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+MeshGenerationDeferrer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "MeshGenerationDeferrer", feature = "UnityEngine+UIElements+UIR+MeshGenerationDeferrer")]
    class MeshGenerationDeferrer: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Fork: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::UnityEngine::UIElements::UIR::MeshGenerationDeferrer_CallbackInfo>>,
            pub m_WorkThenFork: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::UnityEngine::UIElements::UIR::MeshGenerationDeferrer_CallbackInfo>>,
            pub m_Work: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::UnityEngine::UIElements::UIR::MeshGenerationDeferrer_CallbackInfo>>,
            pub m_JobDependentFork: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::UnityEngine::UIElements::UIR::MeshGenerationDeferrer_CallbackInfo>>,
            pub m_JobDependentWorkThenFork: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::UnityEngine::UIElements::UIR::MeshGenerationDeferrer_CallbackInfo>>,
            pub m_JobDependentWork: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::UnityEngine::UIElements::UIR::MeshGenerationDeferrer_CallbackInfo>>,
            pub m_Dependencies: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::Unity::Jobs::JobHandle>>,
            pub m_DependencyMerger: __il::Gc<crate::UnityEngine::UIElements::UIR::JobMerger>,
            pub _disposed_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+MeshGenerationDeferrer+CallbackInfo")]
            pub CallbackInfo = crate::UnityEngine::UIElements::UIR::MeshGenerationDeferrer_CallbackInfo;
        }
        methods {
            inst fn AddMeshGenerationCallback(callback: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshGenerationCallback>, userData: __il::Gc<__il::Il2CppObject>, callbackType: crate::UnityEngine::UIElements::MeshGenerationCallbackType, isJobDependent: bool);
            inst fn AddMeshGenerationJob(jobHandle: crate::Unity::Jobs::JobHandle);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            static fn Invoke(ci: crate::UnityEngine::UIElements::UIR::MeshGenerationDeferrer_CallbackInfo, mgc: __il::Gc<__il::Il2CppObject>);
            ctor fn New();
            inst fn ProcessDeferredWork(meshGenerationContext: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+MeshGenerationDeferrer+CallbackInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "MeshGenerationDeferrer/CallbackInfo", feature = "UnityEngine+UIElements+UIR+MeshGenerationDeferrer+CallbackInfo")]
    struct MeshGenerationDeferrer_CallbackInfo {
        fields {
            pub callback: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshGenerationCallback>,
            pub userData: __il::Gc<__il::Il2CppObject>,
        }
    }
}
