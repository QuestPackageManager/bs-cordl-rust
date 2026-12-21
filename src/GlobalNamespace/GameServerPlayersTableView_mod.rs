use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServerPlayersTableView")]
cordl_type! {
    #[il2cpp("", "GameServerPlayersTableView", feature = "GameServerPlayersTableView")]
    class GameServerPlayersTableView: crate::UnityEngine::MonoBehaviour {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub _tableView: __il::Gc<crate::HMUI::TableView>,
            pub _gameServerPlayerCellPrefab: __il::Gc<crate::GlobalNamespace::GameServerPlayerTableCell>,
            pub _gameServerPlayerCellWithoutSongsPrefab: __il::Gc<crate::GlobalNamespace::GameServerPlayerTableCell>,
            pub _gameServerPlayerCellWithoutModifiersPrefab: __il::Gc<crate::GlobalNamespace::GameServerPlayerTableCell>,
            pub _tableHeaderSongGo: __il::Gc<crate::UnityEngine::GameObject>,
            pub _tableHeaderModifiersGo: __il::Gc<crate::UnityEngine::GameObject>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>,
            pub selectSuggestedLevelEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapKey>>,
            pub selectSuggestedGameplayModifiersEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::GameplayModifiers>>>,
            pub kickPlayerEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub _initialized: bool,
            pub _hasKickPermissions: bool,
            pub _allowSelection: bool,
            pub _showSongSelection: bool,
            pub _showModifierSelection: bool,
            pub _selectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _sortedConnectedPlayers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
            pub _lobbyPlayersDataModel: __il::Gc<crate::GlobalNamespace::ILobbyPlayersDataModel>,
        }
        consts {
            kCellId: &'static str = "Cell";
            kNoModifiersCellId: &'static str = "NoModifierCell";
            kNoSongsCellId: &'static str = "NoSongCell";
        }
        methods {
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, idx: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            inst fn GetCurrentPrefab() -> __il::Gc<crate::GlobalNamespace::GameServerPlayerTableCell>;
            inst fn HandleCellKickPlayer(idx: i32);
            inst fn HandleCellUseBeatmap(idx: i32);
            inst fn HandleCellUseModifiers(idx: i32);
            inst fn Init();
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn SetData(sortedPlayers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>, lobbyPlayersDataModel: __il::Gc<crate::GlobalNamespace::ILobbyPlayersDataModel>, hasKickPermissions: bool, allowSelection: bool, showSongSelection: bool, showModifierSelection: bool, clearSelection: bool);
            inst fn TryGetLobbyPlayerData(idx: i32, player: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::IConnectedPlayer>>, playerData: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::ILobbyPlayerData>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn add_kickPlayerEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_selectSuggestedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::GameplayModifiers>>>);
            inst fn add_selectSuggestedLevelEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapKey>>);
            inst fn get_currentCellId() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_kickPlayerEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_selectSuggestedGameplayModifiersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::GameplayModifiers>>>);
            inst fn remove_selectSuggestedLevelEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::BeatmapKey>>);
        }
    }
}
