use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerBadgesProvider")]
cordl_type! {
    #[il2cpp("", "MultiplayerBadgesProvider", feature = "MultiplayerBadgesProvider")]
    class MultiplayerBadgesProvider: __il::Il2CppObject {
        fields {
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub _multiplayerBadgesModel: __il::Gc<crate::GlobalNamespace::MultiplayerBadgesModelSO>,
        }
        consts {
            kMaxRandomMultiplierAmount: f32 = 1.2f32;
            kMinRandomMultiplierAmount: f32 = 0.8f32;
            kTargetNegativeBadgesCount: i32 = 1i32;
            kTargetPositiveBadgesCount: i32 = 2i32;
        }
        methods {
            ctor fn New();
            inst fn SelectBadgesAndPutThemIntoResults(playerResults: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
