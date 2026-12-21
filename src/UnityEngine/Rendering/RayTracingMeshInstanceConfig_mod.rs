use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RayTracingMeshInstanceConfig")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RayTracingMeshInstanceConfig", feature = "UnityEngine+Rendering+RayTracingMeshInstanceConfig")]
    struct RayTracingMeshInstanceConfig {
        fields {
            pub mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub subMeshIndex: u32,
            pub subMeshFlags: crate::UnityEngine::Rendering::RayTracingSubMeshFlags,
            pub _rayTracingMode_k__BackingField: crate::UnityEngine::Experimental::Rendering::RayTracingMode,
            pub _dynamicGeometry_k__BackingField: bool,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub materialProperties: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub enableTriangleCulling: bool,
            pub frontTriangleCounterClockwise: bool,
            pub layer: i32,
            pub renderingLayerMask: u32,
            pub mask: u32,
            pub motionVectorMode: crate::UnityEngine::MotionVectorGenerationMode,
            pub lightProbeUsage: crate::UnityEngine::Rendering::LightProbeUsage,
            pub lightProbeProxyVolume: __il::Gc<crate::UnityEngine::LightProbeProxyVolume>,
            pub _accelerationStructureBuildFlags_k__BackingField: crate::UnityEngine::Rendering::RayTracingAccelerationStructureBuildFlags,
            pub _accelerationStructureBuildFlagsOverride_k__BackingField: bool,
            pub meshLod: i32,
        }
        methods {
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Mesh_u32_Material1(mesh: __il::Gc<crate::UnityEngine::Mesh>, subMeshIndex: u32, material: __il::Gc<crate::UnityEngine::Material>) = ".ctor";
            inst fn set_accelerationStructureBuildFlags(value: crate::UnityEngine::Rendering::RayTracingAccelerationStructureBuildFlags);
            inst fn set_accelerationStructureBuildFlagsOverride(value: bool);
            inst fn set_dynamicGeometry(value: bool);
            inst fn set_rayTracingMode(value: crate::UnityEngine::Experimental::Rendering::RayTracingMode);
        }
    }
}
