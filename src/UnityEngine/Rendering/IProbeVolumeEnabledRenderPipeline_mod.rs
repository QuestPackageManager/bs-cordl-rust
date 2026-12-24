use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IProbeVolumeEnabledRenderPipeline")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IProbeVolumeEnabledRenderPipeline", feature = "UnityEngine+Rendering+IProbeVolumeEnabledRenderPipeline")]
    interface IProbeVolumeEnabledRenderPipeline, contract = IProbeVolumeEnabledRenderPipeline_Methods {
        methods {
            virtual(1) fn get_maxSHBands() -> crate::UnityEngine::Rendering::ProbeVolumeSHBands;
            virtual(2) fn get_probeVolumeSceneData() -> __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeSceneData>;
            virtual(0) fn get_supportProbeVolume() -> bool;
        }
    }
}
