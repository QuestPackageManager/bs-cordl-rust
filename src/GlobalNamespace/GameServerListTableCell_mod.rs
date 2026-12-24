use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServerListTableCell")]
cordl_type! {
    #[il2cpp("", "GameServerListTableCell", feature = "GameServerListTableCell")]
    class GameServerListTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _serverName: __il::Gc<crate::HMUI::CurvedTextMeshPro>,
            pub _difficultiesText: __il::Gc<crate::HMUI::CurvedTextMeshPro>,
            pub _musicPackText: __il::Gc<crate::HMUI::CurvedTextMeshPro>,
            pub _playerCount: __il::Gc<crate::HMUI::CurvedTextMeshPro>,
            pub _passwordProtected: __il::Gc<crate::UnityEngine::GameObject>,
            pub _songPackMasksModel: __il::Gc<crate::GlobalNamespace::SongPackMasksModel>,
        }
        methods {
            ctor fn New();
            inst fn SetData(player: __il::Gc<crate::GlobalNamespace::INetworkPlayer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
