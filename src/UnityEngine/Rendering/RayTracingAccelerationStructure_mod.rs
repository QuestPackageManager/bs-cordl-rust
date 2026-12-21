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
            #[cfg(feature = "UnityEngine+Rendering+RayTracingAccelerationStructure+ManagementMode")]
            pub ManagementMode = crate::UnityEngine::Rendering::RayTracingAccelerationStructure_ManagementMode;
            #[cfg(feature = "UnityEngine+Rendering+RayTracingAccelerationStructure+RayTracingModeMask")]
            pub RayTracingModeMask = crate::UnityEngine::Rendering::RayTracingAccelerationStructure_RayTracingModeMask;
            #[cfg(feature = "UnityEngine+Rendering+RayTracingAccelerationStructure+Settings")]
            pub Settings = crate::UnityEngine::Rendering::RayTracingAccelerationStructure_Settings;
        }
        methods {
            inst fn AddInstance(config: __il::ByRef<crate::UnityEngine::Rendering::RayTracingMeshInstanceConfig>, matrix: crate::UnityEngine::Matrix4x4, prevMatrix: crate::System::Nullable_1<crate::UnityEngine::Matrix4x4>, id: u32) -> i32;
            inst fn AddMeshInstance(config: crate::UnityEngine::Rendering::RayTracingMeshInstanceConfig, matrix: crate::UnityEngine::Matrix4x4, prevMatrix: __il::Gc<__il::Il2CppObject>, id: u32) -> i32;
            static fn AddMeshInstance_Injected(_unity_self: crate::System::IntPtr, config: __il::ByRef<crate::UnityEngine::Rendering::RayTracingMeshInstanceConfig>, matrix: __il::ByRef<crate::UnityEngine::Matrix4x4>, prevMatrix: __il::Gc<__il::Il2CppObject>, id: u32) -> i32;
            inst fn ClearInstances();
            static fn ClearInstances_Injected(_unity_self: crate::System::IntPtr);
            static fn Create(desc: crate::UnityEngine::Rendering::RayTracingAccelerationStructure_Settings) -> crate::System::IntPtr;
            static fn Create_Injected(desc: __il::ByRef<crate::UnityEngine::Rendering::RayTracingAccelerationStructure_Settings>) -> crate::System::IntPtr;
            static fn Destroy(accelStruct: __il::Gc<crate::UnityEngine::Rendering::RayTracingAccelerationStructure>);
            static fn Destroy_Injected(accelStruct: crate::System::IntPtr);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            ctor fn New(settings: crate::UnityEngine::Rendering::RayTracingAccelerationStructure_Settings);
            inst fn RemoveInstance(handle: i32);
            inst fn RemoveInstance_InstanceID(instanceID: i32);
            static fn RemoveInstance_InstanceID_Injected(_unity_self: crate::System::IntPtr, instanceID: i32);
            inst fn UpdateInstanceID(handle: i32, instanceID: u32);
            inst fn UpdateInstanceID_Handle(handle: i32, id: u32);
            static fn UpdateInstanceID_Handle_Injected(_unity_self: crate::System::IntPtr, handle: i32, id: u32);
            inst fn UpdateInstanceMask(handle: i32, mask: u32);
            inst fn UpdateInstanceMask_Handle(handle: i32, mask: u32);
            static fn UpdateInstanceMask_Handle_Injected(_unity_self: crate::System::IntPtr, handle: i32, mask: u32);
            inst fn UpdateInstanceTransform(handle: i32, matrix: crate::UnityEngine::Matrix4x4);
            inst fn UpdateInstanceTransform_Handle(handle: i32, matrix: crate::UnityEngine::Matrix4x4);
            static fn UpdateInstanceTransform_Handle_Injected(_unity_self: crate::System::IntPtr, handle: i32, matrix: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            inst fn _ctor(settings: crate::UnityEngine::Rendering::RayTracingAccelerationStructure_Settings) = ".ctor";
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RayTracingAccelerationStructure+ManagementMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RayTracingAccelerationStructure/ManagementMode")]
    enum RayTracingAccelerationStructure_ManagementMode: i32 {
        Automatic = 1i32,
        Manual = 0i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RayTracingAccelerationStructure+RayTracingModeMask"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RayTracingAccelerationStructure/RayTracingModeMask")]
    enum RayTracingAccelerationStructure_RayTracingModeMask: i32 {
        DynamicGeometry = 8i32,
        DynamicGeometryManualUpdate = 16i32,
        DynamicTransform = 4i32,
        Everything = 30i32,
        Nothing = 0i32,
        Static = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RayTracingAccelerationStructure+Settings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RayTracingAccelerationStructure/Settings", feature = "UnityEngine+Rendering+RayTracingAccelerationStructure+Settings")]
    struct RayTracingAccelerationStructure_Settings {
        fields {
            pub managementMode: crate::UnityEngine::Rendering::RayTracingAccelerationStructure_ManagementMode,
            pub rayTracingModeMask: crate::UnityEngine::Rendering::RayTracingAccelerationStructure_RayTracingModeMask,
            pub layerMask: i32,
            pub _buildFlagsStaticGeometries_k__BackingField: crate::UnityEngine::Rendering::RayTracingAccelerationStructureBuildFlags,
            pub _buildFlagsDynamicGeometries_k__BackingField: crate::UnityEngine::Rendering::RayTracingAccelerationStructureBuildFlags,
            pub _enableCompaction_k__BackingField: bool,
        }
        methods {
            inst fn _ctor() = ".ctor";
            inst fn set_buildFlagsDynamicGeometries(value: crate::UnityEngine::Rendering::RayTracingAccelerationStructureBuildFlags);
            inst fn set_buildFlagsStaticGeometries(value: crate::UnityEngine::Rendering::RayTracingAccelerationStructureBuildFlags);
            inst fn set_enableCompaction(value: bool);
        }
    }
}
