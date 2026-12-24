use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LeaderboardEntry")]
cordl_type! {
    #[il2cpp("", "LeaderboardEntry", feature = "LeaderboardEntry")]
    class LeaderboardEntry: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _scoreText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _playerNameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _rankText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _color: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn SetScore(score: i32, playerName: __il::Gc<__il::Il2CppString>, rank: i32, highlighted: bool, showSeparator: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
