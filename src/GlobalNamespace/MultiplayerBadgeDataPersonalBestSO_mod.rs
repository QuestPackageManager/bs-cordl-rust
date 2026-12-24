use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerBadgeDataPersonalBestSO")]
cordl_type! {
    #[il2cpp("", "MultiplayerBadgeDataPersonalBestSO", feature = "MultiplayerBadgeDataPersonalBestSO")]
    class MultiplayerBadgeDataPersonalBestSO: crate::GlobalNamespace::MultiplayerBadgeDataSO, marker = UnityObject {
        fields {
            pub _weight: f32,
        }
        methods {
            virtual(4) fn CalculateBadgeData(resultsData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, randomMultiplier: f32) -> __il::Gc<crate::GlobalNamespace::MultiplayerBadgeAwardData>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
