use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LobbyPlayerData")]
cordl_type! {
    #[il2cpp("", "LobbyPlayerData", feature = "LobbyPlayerData")]
    class LobbyPlayerData: crate::GlobalNamespace::LevelGameplaySetupData {
        implements {
            crate::GlobalNamespace::ILevelGameplaySetupData,
            crate::GlobalNamespace::ILobbyPlayerData,
        }
        fields {
            pub _isPartyOwner_k__BackingField: bool,
            pub _isActive_k__BackingField: bool,
            pub _isReady_k__BackingField: bool,
            pub _isInLobby_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isActive() -> bool;
            inst fn get_isInLobby() -> bool;
            inst fn get_isPartyOwner() -> bool;
            inst fn get_isReady() -> bool;
            inst fn set_isActive(value: bool);
            inst fn set_isInLobby(value: bool);
            inst fn set_isPartyOwner(value: bool);
            inst fn set_isReady(value: bool);
        }
    }
}
