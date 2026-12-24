use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LeaderboardTableCell")]
cordl_type! {
    #[il2cpp("", "LeaderboardTableCell", feature = "LeaderboardTableCell")]
    class LeaderboardTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _rankText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _playerNameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _scoreText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _fullComboText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _normalColor: crate::UnityEngine::Color,
            pub _specialScoreColor: crate::UnityEngine::Color,
            pub _separatorImage: __il::Gc<crate::UnityEngine::UI::Image>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_playerName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_playerName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_rank(value: i32);
            inst fn set_score(value: i32);
            inst fn set_showFullCombo(value: bool);
            inst fn set_showSeparator(value: bool);
            inst fn set_specialScore(value: bool);
        }
    }
}
