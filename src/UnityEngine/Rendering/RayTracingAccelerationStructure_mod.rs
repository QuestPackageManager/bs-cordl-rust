use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RayTracingAccelerationStructure")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RayTracingAccelerationStructure", feature = "UnityEngine+Rendering+RayTracingAccelerationStructure")]
    class RayTracingAccelerationStructure: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RayTracingAccelerationStructure+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Rendering::RayTracingAccelerationStructure_BindingsMarshaller;
            #[cfg(feature = "UnityEngine+Rendering+RayTracingAccelerationStructure+BuildSettings")]
            pub BuildSettings = crate::UnityEngine::Rendering::RayTracingAccelerationStructure_BuildSettings;
        }
        methods {
            static fn Destroy(accelStruct: __il::Gc<crate::UnityEngine::Rendering::RayTracingAccelerationStructure>);
            static fn Destroy_Injected(accelStruct: crate::System::IntPtr);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RayTracingAccelerationStructure+BindingsMarshaller"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RayTracingAccelerationStructure/BindingsMarshaller", feature = "UnityEngine+Rendering+RayTracingAccelerationStructure+BindingsMarshaller")]
    class RayTracingAccelerationStructure_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(rayTracingAccelerationStructure: __il::Gc<crate::UnityEngine::Rendering::RayTracingAccelerationStructure>) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RayTracingAccelerationStructure+BuildSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RayTracingAccelerationStructure/BuildSettings", feature = "UnityEngine+Rendering+RayTracingAccelerationStructure+BuildSettings")]
    struct RayTracingAccelerationStructure_BuildSettings {
        fields {
            pub _buildFlags_k__BackingField: crate::UnityEngine::Rendering::RayTracingAccelerationStructureBuildFlags,
            pub _relativeOrigin_k__BackingField: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn _ctor() = ".ctor";
            inst fn set_buildFlags(value: crate::UnityEngine::Rendering::RayTracingAccelerationStructureBuildFlags);
            inst fn set_relativeOrigin(value: crate::UnityEngine::Vector3);
        }
    }
}
