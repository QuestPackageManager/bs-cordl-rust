use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServersListTableView")]
cordl_type! {
    #[il2cpp("", "GameServersListTableView", feature = "GameServersListTableView")]
    class GameServersListTableView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::TableViewWithDetailCell_IDataSource,
        }
        fields {
            pub _tableView: __il::Gc<crate::GlobalNamespace::TableViewWithDetailCell>,
            pub _gameServerListCellPrefab: __il::Gc<crate::GlobalNamespace::GameServerListTableCell>,
            pub _gameServerDetailCellPrefab: __il::Gc<crate::GlobalNamespace::GameServerListDetailTableCell>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub joinButtonPressedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>,
            pub _isInitialized: bool,
            pub _gamesList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>,
            pub _selectedServer: __il::Gc<crate::GlobalNamespace::INetworkPlayer>,
        }
        consts {
            kCellReuseIdentifier: &'static str = "Cell";
            kDetailCellReuseIdentifier: &'static str = "DetailCell";
        }
        methods {
            inst fn CellForContent(tableView: __il::Gc<crate::GlobalNamespace::TableViewWithDetailCell>, idx: i32, detailOpened: bool) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellForDetail(tableView: __il::Gc<crate::GlobalNamespace::TableViewWithDetailCell>, contentIdx: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize() -> f32;
            inst fn HandleGameServerListDetailTableCellJoinServerButtonWasPressed();
            inst fn HandleTableViewDidDeselectCellWithIdx(arg1: __il::Gc<crate::GlobalNamespace::TableViewWithDetailCell>, arg2: i32);
            inst fn HandleTableViewDidSelectCellWithIdx(tableView: __il::Gc<crate::HMUI::TableView>, id: i32);
            inst fn Init();
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn OnDestroy();
            inst fn SetData(servers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>, clearSelection: bool);
            inst fn _ctor() = ".ctor";
            inst fn add_joinButtonPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            inst fn remove_joinButtonPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
        }
    }
}
