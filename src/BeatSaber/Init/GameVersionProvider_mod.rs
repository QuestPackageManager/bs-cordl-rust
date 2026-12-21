use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Init+GameVersionProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.Init", "GameVersionProvider", feature = "BeatSaber+Init+GameVersionProvider")]
    class GameVersionProvider: __il::Il2CppObject {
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
