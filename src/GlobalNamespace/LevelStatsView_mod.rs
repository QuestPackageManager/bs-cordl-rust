use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelStatsView")]
cordl_type! {
    #[il2cpp("", "LevelStatsView", feature = "LevelStatsView")]
    class LevelStatsView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _highScoreText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _maxComboText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _maxRankText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            inst fn Hide();
            ctor fn New();
            inst fn ShowStats_ByRef_PlayerData0(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, playerData: __il::Gc<crate::GlobalNamespace::PlayerData>) = "ShowStats";
            inst fn ShowStats_PlayerLevelStatsData1(playerLevelStats: __il::Gc<crate::GlobalNamespace::PlayerLevelStatsData>) = "ShowStats";
            inst fn _ctor() = ".ctor";
        }
    }
}
