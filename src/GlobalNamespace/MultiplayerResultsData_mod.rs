use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerResultsData")]
cordl_type! {
    #[il2cpp("", "MultiplayerResultsData", feature = "MultiplayerResultsData")]
    class MultiplayerResultsData: __il::Il2CppObject {
        fields {
            pub _gameId: __il::Gc<__il::Il2CppString>,
            pub _localPlayerResultData: __il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>,
            pub _otherPlayersData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>,
            pub _allPlayersSortedData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>,
        }
        methods {
            ctor fn New(gameId: __il::Gc<__il::Il2CppString>, localPlayerResultData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>, otherPlayersResultData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>, badgesProvider: __il::Gc<crate::GlobalNamespace::MultiplayerBadgesProvider>, multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>);
            inst fn _ctor(gameId: __il::Gc<__il::Il2CppString>, localPlayerResultData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>, otherPlayersResultData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>, badgesProvider: __il::Gc<crate::GlobalNamespace::MultiplayerBadgesProvider>, multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>) = ".ctor";
            inst fn get_allPlayersSortedData() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>;
            inst fn get_gameId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_localPlayerResultData() -> __il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>;
            inst fn get_otherPlayersData() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>;
        }
    }
}
