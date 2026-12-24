use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ImmediateRankUIPanel")]
cordl_type! {
    #[il2cpp("", "ImmediateRankUIPanel", feature = "ImmediateRankUIPanel")]
    class ImmediateRankUIPanel: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _rankText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _relativeScoreText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _relativeScoreAndImmediateRankCounter: __il::Gc<crate::GlobalNamespace::RelativeScoreAndImmediateRankCounter>,
            pub _stringBuilder: __il::Gc<crate::System::Text::StringBuilder>,
            pub _prevRelativeScore: f32,
            pub _prevImmediateRank: crate::GlobalNamespace::RankModel_Rank,
        }
        methods {
            inst fn HandleRelativeScoreAndImmediateRankCounterRelativeScoreOrImmediateRankDidChange();
            ctor fn New();
            inst fn RefreshUI();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
