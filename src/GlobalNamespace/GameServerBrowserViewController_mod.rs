use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServerBrowserViewController")]
cordl_type! {
    #[il2cpp("", "GameServerBrowserViewController", feature = "GameServerBrowserViewController")]
    class GameServerBrowserViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _filterServersButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _filterText: __il::Gc<crate::GlobalNamespace::GameServersFilterText>,
            pub _createServerButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _gameServersListTableView: __il::Gc<crate::GlobalNamespace::GameServersListTableView>,
            pub _mainLoadingControl: __il::Gc<crate::GlobalNamespace::LoadingControl>,
            pub _smallLoadingControl: __il::Gc<crate::GlobalNamespace::LoadingControl>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
