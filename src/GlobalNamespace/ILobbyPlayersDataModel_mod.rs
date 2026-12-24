use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILobbyPlayersDataModel")]
cordl_type! {
    #[il2cpp("", "ILobbyPlayersDataModel", feature = "ILobbyPlayersDataModel")]
    interface ILobbyPlayersDataModel, contract = ILobbyPlayersDataModel_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>>>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>>>,
            crate::System::Collections::Generic::IReadOnlyDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(14) fn Activate();
            virtual(12) fn ClearData();
            virtual(5) fn ClearLocalPlayerBeatmapLevel();
            virtual(7) fn ClearLocalPlayerGameplayModifiers();
            virtual(13) fn ClearRecommendations();
            virtual(15) fn Deactivate();
            virtual(11) fn RequestKickPlayer(kickedUserId: __il::Gc<__il::Il2CppString>);
            virtual(4) fn SetLocalPlayerBeatmapLevel(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>);
            virtual(6) fn SetLocalPlayerGameplayModifiers(modifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            virtual(8) fn SetLocalPlayerIsActive(isActive: bool);
            virtual(10) fn SetLocalPlayerIsInLobby(isInLobby: bool);
            virtual(9) fn SetLocalPlayerIsReady(isReady: bool);
            virtual(0) fn add_didChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(2) fn get_localUserId() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn get_partyOwnerId() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn remove_didChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
