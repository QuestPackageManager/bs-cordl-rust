use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+Telemetry")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "Telemetry", feature = "Meta+XR+BuildingBlocks+Telemetry")]
    class Telemetry: __il::Il2CppObject {
        methods {
            static fn AddBlockInfo(marker: crate::GlobalNamespace::OVRTelemetryMarker, block: __il::Gc<crate::Meta::XR::BuildingBlocks::BuildingBlock>) -> crate::GlobalNamespace::OVRTelemetryMarker;
            static fn AddBlockVariantInfo(marker: crate::GlobalNamespace::OVRTelemetryMarker, block: __il::Gc<crate::Meta::XR::BuildingBlocks::BuildingBlock>) -> crate::GlobalNamespace::OVRTelemetryMarker;
            static fn AddInstallationRoutineInfo(marker: crate::GlobalNamespace::OVRTelemetryMarker, checkpoint: __il::Gc<crate::Meta::XR::BuildingBlocks::InstallationRoutineCheckpoint>) -> crate::GlobalNamespace::OVRTelemetryMarker;
            static fn AddSceneInfo(marker: crate::GlobalNamespace::OVRTelemetryMarker, scene: crate::UnityEngine::SceneManagement::Scene) -> crate::GlobalNamespace::OVRTelemetryMarker;
        }
    }
}
