use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RayTracingAccelerationStructureResource"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RayTracingAccelerationStructureResource", feature = "UnityEngine+Rendering+RenderGraphModule+RayTracingAccelerationStructureResource")]
    class RayTracingAccelerationStructureResource: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResource_2<crate::UnityEngine::Rendering::RenderGraphModule::RayTracingAccelerationStructureDesc, __il::Gc<crate::UnityEngine::Rendering::RayTracingAccelerationStructure>> {
        methods {
            virtual(5) fn GetName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
