use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILobbyPlayerData")]
cordl_type! {
    #[il2cpp("", "ILobbyPlayerData", feature = "ILobbyPlayerData")]
    interface ILobbyPlayerData, contract = ILobbyPlayerData_Methods {
        implements {
            crate::GlobalNamespace::ILevelGameplaySetupData,
        }
        methods {
            virtual(2) fn get_isActive() -> bool;
            virtual(6) fn get_isInLobby() -> bool;
            virtual(0) fn get_isPartyOwner() -> bool;
            virtual(4) fn get_isReady() -> bool;
            virtual(3) fn set_isActive(value: bool);
            virtual(7) fn set_isInLobby(value: bool);
            virtual(1) fn set_isPartyOwner(value: bool);
            virtual(5) fn set_isReady(value: bool);
        }
    }
}
