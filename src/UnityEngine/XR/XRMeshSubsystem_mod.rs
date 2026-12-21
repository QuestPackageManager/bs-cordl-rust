use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+XRMeshSubsystem")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRMeshSubsystem", feature = "UnityEngine+XR+XRMeshSubsystem")]
    class XRMeshSubsystem: crate::UnityEngine::IntegratedSubsystem_1<__il::Gc<__il::Il2CppObject>> {
        types {
            #[cfg(feature = "UnityEngine+XR+XRMeshSubsystem+MeshTransformList")]
            pub MeshTransformList = crate::UnityEngine::XR::XRMeshSubsystem_MeshTransformList;
        }
        methods {
            inst fn InvokeMeshReadyDelegate(result: crate::UnityEngine::XR::MeshGenerationResult, onMeshGenerationComplete: __il::Gc<crate::System::Action_1<crate::UnityEngine::XR::MeshGenerationResult>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+XRMeshSubsystem+MeshTransformList")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRMeshSubsystem/MeshTransformList", feature = "UnityEngine+XR+XRMeshSubsystem+MeshTransformList")]
    struct XRMeshSubsystem_MeshTransformList {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Self: crate::System::IntPtr,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            static fn Dispose_IntPtr1(_cordl_self: crate::System::IntPtr) = "Dispose";
        }
    }
}
