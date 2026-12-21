use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Init+GameVersionProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.Init", "GameVersionProvider", feature = "BeatSaber+Init+GameVersionProvider")]
    class GameVersionProvider: __il::Il2CppObject {
        fields {
            pub _versionTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::Init::GameVersion>>>,
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
        }
        methods {
            static fn GetBuildId() -> u64;
            static fn GetBuildTimeGameVersion() -> __il::Gc<crate::BeatSaber::Init::GameVersion>;
            static fn GetContentVersion() -> crate::BeatSaber::Init::GameVersion_Content;
            inst fn GetVersion() -> __il::Gc<crate::BeatSaber::Init::GameVersion>;
            ctor fn New();
            static fn NoDomainReloadInit();
            inst fn _ctor() = ".ctor";
        }
    }
}
