use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+HMDDeviceDetector")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay", "HMDDeviceDetector", feature = "BeatSaber+Analytics+Gameplay+HMDDeviceDetector")]
    class HMDDeviceDetector: __il::Il2CppObject {
        methods {
            static fn DetectHMDPlatform() -> __il::Gc<__il::Il2CppString>;
            static fn EnsureOSBuildInfoCached();
            static fn GetOSBuildNumber() -> __il::Gc<__il::Il2CppString>;
            static fn GetOSVersion() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
