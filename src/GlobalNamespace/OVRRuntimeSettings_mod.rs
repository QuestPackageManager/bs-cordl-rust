use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRRuntimeSettings")]
cordl_type! {
    #[il2cpp("", "OVRRuntimeSettings", feature = "OVRRuntimeSettings")]
    class OVRRuntimeSettings: crate::GlobalNamespace::OVRRuntimeAssetsBase, marker = UnityObject {
        fields {
            pub handSkeletonVersion: crate::GlobalNamespace::OVRHandSkeletonVersion,
            pub colorSpace: crate::GlobalNamespace::OVRManager_ColorSpace,
            pub requestsVisualFaceTracking: bool,
            pub requestsAudioFaceTracking: bool,
            pub enableFaceTrackingVisemesOutput: bool,
            pub telemetryProjectGuid: __il::Gc<__il::Il2CppString>,
            pub bodyTrackingFidelity: crate::GlobalNamespace::OVRPlugin_BodyTrackingFidelity2,
            pub bodyTrackingJointSet: crate::GlobalNamespace::OVRPlugin_BodyJointSet,
        }
        consts {
            _assetName: &'static str = "OculusRuntimeSettings";
        }
        methods {
            static fn GetRuntimeSettings() -> __il::Gc<crate::GlobalNamespace::OVRRuntimeSettings>;
            static fn HandleSettingsCreated(settings: __il::Gc<crate::GlobalNamespace::OVRRuntimeSettings>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_BodyTrackingFidelity() -> crate::GlobalNamespace::OVRPlugin_BodyTrackingFidelity2;
            inst fn get_BodyTrackingJointSet() -> crate::GlobalNamespace::OVRPlugin_BodyJointSet;
            inst fn get_EnableFaceTrackingVisemesOutput() -> bool;
            inst fn get_HandSkeletonVersion() -> crate::GlobalNamespace::OVRHandSkeletonVersion;
            static fn get_Instance() -> __il::Gc<crate::GlobalNamespace::OVRRuntimeSettings>;
            inst fn get_RequestsAudioFaceTracking() -> bool;
            inst fn get_RequestsVisualFaceTracking() -> bool;
            inst fn get_TelemetryProjectGuid() -> __il::Gc<__il::Il2CppString>;
            inst fn set_BodyTrackingFidelity(value: crate::GlobalNamespace::OVRPlugin_BodyTrackingFidelity2);
            inst fn set_BodyTrackingJointSet(value: crate::GlobalNamespace::OVRPlugin_BodyJointSet);
            inst fn set_EnableFaceTrackingVisemesOutput(value: bool);
            inst fn set_HandSkeletonVersion(value: crate::GlobalNamespace::OVRHandSkeletonVersion);
            inst fn set_RequestsAudioFaceTracking(value: bool);
            inst fn set_RequestsVisualFaceTracking(value: bool);
        }
    }
}
