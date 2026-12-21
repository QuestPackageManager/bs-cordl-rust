use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Painter2D")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Painter2D", feature = "UnityEngine+UIElements+Painter2D")]
    class Painter2D: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ctx: __il::Gc<__il::Il2CppObject>,
            pub m_DetachedAllocator: __il::Gc<crate::UnityEngine::UIElements::UIR::DetachedAllocator>,
            pub m_Handle: crate::UnityEngine::UIElements::SafeHandleAccess,
            pub m_CachedFillGradient: crate::UnityEngine::UIElements::FillGradient,
            pub m_CachedFillTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_CachedStrokeFillGradient: crate::UnityEngine::UIElements::FillGradient,
            pub m_CachedDashPattern: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub m_JobSnapshots: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::Painter2D_Painter2DJobData>>,
            pub m_VectorImageToRelease: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VectorImage>>>,
            pub m_JobParameters: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::UIElements::Painter2D_Painter2DJobData>,
            pub m_Disposed: bool,
            pub m_OnMeshGenerationDelegate: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshGenerationCallback>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Painter2D+Painter2DJob")]
            pub Painter2DJob = crate::UnityEngine::UIElements::Painter2D_Painter2DJob;
            #[cfg(feature = "UnityEngine+UIElements+Painter2D+Painter2DJobData")]
            pub Painter2DJobData = crate::UnityEngine::UIElements::Painter2D_Painter2DJobData;
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New_1();
            ctor fn New_Gc0(ctx: __il::Gc<__il::Il2CppObject>);
            inst fn OnMeshGeneration(ctx: __il::Gc<__il::Il2CppObject>, data: __il::Gc<__il::Il2CppObject>);
            inst fn Reset();
            inst fn ScheduleJobs(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Gc0(ctx: __il::Gc<__il::Il2CppObject>) = ".ctor";
            static fn set_isPainterActive(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Painter2D+Painter2DJob")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Painter2D/Painter2DJob", feature = "UnityEngine+UIElements+Painter2D+Painter2DJob")]
    struct Painter2D_Painter2DJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub painterHandle: crate::System::IntPtr,
            pub allocator: crate::UnityEngine::UIElements::TempMeshAllocator,
            pub jobParameters: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Painter2D_Painter2DJobData>,
        }
        methods {
            inst fn Execute(i: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Painter2D+Painter2DJobData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Painter2D/Painter2DJobData", feature = "UnityEngine+UIElements+Painter2D+Painter2DJobData")]
    struct Painter2D_Painter2DJobData {
        fields {
            pub node: crate::UnityEngine::UIElements::UnsafeMeshGenerationNode,
            pub snapshotIndex: i32,
            pub vectorImagePtr: crate::System::IntPtr,
            pub texturePtr: crate::System::IntPtr,
        }
    }
}
