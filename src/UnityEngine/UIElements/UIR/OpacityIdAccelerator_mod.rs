use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+OpacityIdAccelerator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "OpacityIdAccelerator", feature = "UnityEngine+UIElements+UIR+OpacityIdAccelerator")]
    class OpacityIdAccelerator: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Jobs: crate::Unity::Collections::NativeArray_1<crate::Unity::Jobs::JobHandle>,
            pub m_NextJobIndex: i32,
            pub _disposed_k__BackingField: bool,
        }
        consts {
            k_JobLimit: i32 = 256i32;
            k_VerticesPerBatch: i32 = 128i32;
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+OpacityIdAccelerator+OpacityIdUpdateJob")]
            pub OpacityIdUpdateJob = crate::UnityEngine::UIElements::UIR::OpacityIdAccelerator_OpacityIdUpdateJob;
        }
        methods {
            inst fn CompleteJobs();
            inst fn CreateJob(oldVerts: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>, newVerts: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>, opacityData: crate::UnityEngine::Color32, vertexCount: i32);
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+OpacityIdAccelerator+OpacityIdUpdateJob")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "OpacityIdAccelerator/OpacityIdUpdateJob", feature = "UnityEngine+UIElements+UIR+OpacityIdAccelerator+OpacityIdUpdateJob")]
    struct OpacityIdAccelerator_OpacityIdUpdateJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub oldVerts: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>,
            pub newVerts: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>,
            pub opacityData: crate::UnityEngine::Color32,
        }
        methods {
            inst fn Execute(i: i32);
        }
    }
}
