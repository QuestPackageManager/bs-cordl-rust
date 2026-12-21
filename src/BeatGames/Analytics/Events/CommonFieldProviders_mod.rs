use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatGames+Analytics+Events+CommonFieldProviders")]
cordl_type! {
    #[il2cpp("BeatGames.Analytics.Events", "CommonFieldProviders", feature = "BeatGames+Analytics+Events+CommonFieldProviders")]
    class CommonFieldProviders: __il::Il2CppObject {
        methods {
            static fn get_DeviceType() -> __il::Gc<__il::Il2CppString>;
            static fn get_RuntimePlatform() -> __il::Gc<__il::Il2CppString>;
            static fn get_VROSMajorVersion() -> i32;
        }
    }
}
