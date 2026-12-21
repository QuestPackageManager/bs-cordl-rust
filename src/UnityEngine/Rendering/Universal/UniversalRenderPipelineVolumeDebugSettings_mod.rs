use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineVolumeDebugSettings"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineVolumeDebugSettings", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineVolumeDebugSettings")]
    class UniversalRenderPipelineVolumeDebugSettings: crate::UnityEngine::Rendering::VolumeDebugSettings_1<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(20) fn get_selectedCameraLayerMask() -> crate::UnityEngine::LayerMask;
            virtual(21) fn get_selectedCameraPosition() -> crate::UnityEngine::Vector3;
            virtual(19) fn get_selectedCameraVolumeStack() -> __il::Gc<crate::UnityEngine::Rendering::VolumeStack>;
            virtual(22) fn get_targetRenderPipeline() -> __il::Gc<crate::System::Type>;
        }
    }
}
