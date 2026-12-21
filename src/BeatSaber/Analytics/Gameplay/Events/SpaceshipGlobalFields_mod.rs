use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+Events+SpaceshipGlobalFields")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.Events", "SpaceshipGlobalFields", feature = "BeatSaber+Analytics+Gameplay+Events+SpaceshipGlobalFields")]
    class SpaceshipGlobalFields: __il::Il2CppObject {
        methods {
            static fn SetGlobalAppID(appId: u64);
            static fn get_appId() -> u64;
            static fn get_buildVersion() -> __il::Gc<__il::Il2CppString>;
            static fn get_userType() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
