use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLeaderboardPanelItem")]
cordl_type! {
    #[il2cpp("", "MultiplayerLeaderboardPanelItem", feature = "MultiplayerLeaderboardPanelItem")]
    class MultiplayerLeaderboardPanelItem: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _playerNameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _scoreText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _positionText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _backgroundImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _normalPlayerTextColor: crate::UnityEngine::Color,
            pub _failedPlayerTextColor: crate::UnityEngine::Color,
            pub _firstPlayerBackgroundColor: crate::UnityEngine::Color,
            pub _lastPlayerBackgroundColor: crate::UnityEngine::Color,
            pub _prevPosition: i32,
            pub _prevPlayerName: __il::Gc<__il::Il2CppString>,
            pub _prevScore: i32,
            pub _prevFailed: bool,
            pub _prevNumberOfPlayers: i32,
        }
        methods {
            ctor fn New();
            inst fn SetData(position: i32, playerName: __il::Gc<__il::Il2CppString>, score: i32, failed: bool, numberOfPlayers: i32);
            inst fn _ctor() = ".ctor";
            inst fn set_hide(value: bool);
        }
    }
}
