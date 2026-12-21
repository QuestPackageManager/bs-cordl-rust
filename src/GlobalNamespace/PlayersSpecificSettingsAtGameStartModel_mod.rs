use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayersSpecificSettingsAtGameStartModel")]
cordl_type! {
    #[il2cpp("", "PlayersSpecificSettingsAtGameStartModel", feature = "PlayersSpecificSettingsAtGameStartModel")]
    class PlayersSpecificSettingsAtGameStartModel: __il::Il2CppObject {
        fields {
            pub _localPlayerSpecificSettings_k__BackingField: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>,
            pub _playersAtGameStartNetSerializable_k__BackingField: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
        }
        methods {
            inst fn GetPlayerSpecificSettingsForUserId(userId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>;
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, localPlayerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>);
            inst fn SaveFromNetSerializable(playersAtGameStartNetSerializable: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>);
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, localPlayerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>) = ".ctor";
            inst fn get_localPlayerSpecificSettings() -> __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>;
            inst fn get_playersAtGameStart() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>;
            inst fn get_playersAtGameStartNetSerializable() -> __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>;
            inst fn set_localPlayerSpecificSettings(value: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>);
            inst fn set_playersAtGameStartNetSerializable(value: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>);
        }
    }
}
