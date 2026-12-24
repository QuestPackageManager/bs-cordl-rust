use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkPlayersTableView")]
cordl_type! {
    #[il2cpp("", "NetworkPlayersTableView", feature = "NetworkPlayersTableView")]
    class NetworkPlayersTableView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub _tableView: __il::Gc<crate::HMUI::TableView>,
            pub _playerCellPrefab: __il::Gc<crate::GlobalNamespace::NetworkPlayerTableCell>,
            pub _optionsCellPrefab: __il::Gc<crate::GlobalNamespace::NetworkPlayerOptionsTableCell>,
            pub _headerCellPrefab: __il::Gc<crate::GlobalNamespace::LevelPackHeaderTableCell>,
            pub _rowHeight: f32,
            pub _cellInfo: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::NetworkPlayersTableView_CellInfo>>>,
            pub _selectedCellIndex: i32,
            pub _selectedPlayerID: __il::Gc<__il::Il2CppString>,
            pub _selectedCellHasOptions: bool,
        }
        consts {
            kHeaderCellIdentifier: &'static str = "HeaderCell";
            kOptionsCellIdentifier: &'static str = "OptionsCell";
            kPlayerCellIdentifier: &'static str = "PlayerCell";
        }
        types {
            #[cfg(feature = "NetworkPlayersTableView+CellInfo")]
            pub CellInfo = crate::GlobalNamespace::NetworkPlayersTableView_CellInfo;
        }
        methods {
            inst fn AddPlayers(players: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>, title: __il::Gc<__il::Il2CppString>);
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, row: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            inst fn HandleCellWasPressed(tableView: __il::Gc<crate::HMUI::TableView>, tableCell: __il::Gc<crate::HMUI::TableCell>);
            static fn HasVisibleOptions(player: __il::Gc<crate::GlobalNamespace::INetworkPlayer>) -> bool;
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn SetParties(partyPlayers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>, otherPlayers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>, myPartyTitle: __il::Gc<__il::Il2CppString>, otherPlayersTitle: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_NetworkPlayersTableView+CellInfo")]
cordl_type! {
    #[il2cpp("", "NetworkPlayersTableView/CellInfo", feature = "NetworkPlayersTableView+CellInfo")]
    class NetworkPlayersTableView_CellInfo: __il::Il2CppObject {
        fields {
            pub _cordl_type: crate::GlobalNamespace::NetworkPlayersTableView_CellInfo_CellType,
            pub headerString: __il::Gc<__il::Il2CppString>,
            pub player: __il::Gc<crate::GlobalNamespace::INetworkPlayer>,
            pub lastCellInParty: bool,
        }
        types {
            #[cfg(feature = "NetworkPlayersTableView+CellInfo+CellType")]
            pub CellType = crate::GlobalNamespace::NetworkPlayersTableView_CellInfo_CellType;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_NetworkPlayersTableView+CellInfo+CellType")]
cordl_type! {
    #[il2cpp("", "NetworkPlayersTableView/CellInfo/CellType")]
    enum NetworkPlayersTableView_CellInfo_CellType: i32 {
        Header = 0i32,
        Options = 2i32,
        Player = 1i32,
    }
}
