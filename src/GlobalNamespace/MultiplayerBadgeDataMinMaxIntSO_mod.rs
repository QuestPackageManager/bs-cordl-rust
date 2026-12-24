use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerBadgeDataMinMaxIntSO")]
cordl_type! {
    #[il2cpp("", "MultiplayerBadgeDataMinMaxIntSO", feature = "MultiplayerBadgeDataMinMaxIntSO")]
    class MultiplayerBadgeDataMinMaxIntSO: crate::GlobalNamespace::MultiplayerBadgeDataSO, contract = MultiplayerBadgeDataMinMaxIntSO_Methods, marker = UnityObject {
        fields {
            pub _minMax: crate::GlobalNamespace::MultiplayerBadgeMinMax,
            pub _weightMultiplier: f32,
        }
        methods {
            virtual(4) fn CalculateBadgeData(resultsData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, randomMultiplier: f32) -> __il::Gc<crate::GlobalNamespace::MultiplayerBadgeAwardData>;
            inst fn CalculateMax(resultsData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>, randomMultiplier: f32) -> __il::Gc<crate::GlobalNamespace::MultiplayerBadgeAwardData>;
            inst fn CalculateMin(resultsData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>, randomMultiplier: f32) -> __il::Gc<crate::GlobalNamespace::MultiplayerBadgeAwardData>;
            abstract(5) fn GetValue(result: __il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
