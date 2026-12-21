use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RayTracingAccelerationStructureHandle"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RayTracingAccelerationStructureHandle", feature = "UnityEngine+Rendering+RenderGraphModule+RayTracingAccelerationStructureHandle")]
    struct RayTracingAccelerationStructureHandle {
        fields {
            pub handle: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle,
        }
        methods {
            inst fn IsValid() -> bool;
            inst fn _ctor(handle: i32) = ".ctor";
            static fn get_nullHandle() -> crate::UnityEngine::Rendering::RenderGraphModule::RayTracingAccelerationStructureHandle;
            static fn op_Implicit(handle: crate::UnityEngine::Rendering::RenderGraphModule::RayTracingAccelerationStructureHandle) -> __il::Gc<crate::UnityEngine::Rendering::RayTracingAccelerationStructure>;
        }
    }
}
