use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerScoreProvider")]
cordl_type! {
    #[il2cpp("", "MultiplayerScoreProvider", feature = "MultiplayerScoreProvider")]
    class MultiplayerScoreProvider: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _scoreSyncStateManager: __il::Gc<crate::GlobalNamespace::IScoreSyncStateManager>,
            pub _firstPlayer_k__BackingField: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>,
            pub firstPlayerDidChangeEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>>>,
            pub _sharedOffsetSyncTime: i64,
            pub _rankedPlayers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>>>,
            pub _players: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>>>,
        }
        types {
            #[cfg(feature = "MultiplayerScoreProvider+RankedPlayer")]
            pub RankedPlayer = crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer;
        }
        methods {
            inst fn GetPositionOfPlayer(userId: __il::Gc<__il::Il2CppString>) -> i32;
            ctor fn New();
            inst fn TryGetScore(userId: __il::Gc<__il::Il2CppString>, data: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>>) -> bool;
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_firstPlayerDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>>>);
            inst fn get_firstPlayer() -> __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>;
            inst fn get_rankedPlayers() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>>>;
            inst fn get_scoresAvailable() -> bool;
            inst fn remove_firstPlayerDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>>>);
            inst fn set_firstPlayer(value: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>);
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerScoreProvider+RankedPlayer")]
cordl_type! {
    #[il2cpp("", "MultiplayerScoreProvider/RankedPlayer", feature = "MultiplayerScoreProvider+RankedPlayer")]
    class MultiplayerScoreProvider_RankedPlayer: __il::Il2CppObject {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>>,
        }
        fields {
            pub _multiplayerSyncState: __il::Gc<crate::GlobalNamespace::MultiplayerSyncState_3<crate::GlobalNamespace::StandardScoreSyncState, crate::GlobalNamespace::StandardScoreSyncState_Score, i32>>,
            pub _scoreSyncManager: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider>,
        }
        methods {
            inst fn CompareTo(other: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>) -> i32;
            ctor fn New(multiplayerSyncState: __il::Gc<crate::GlobalNamespace::MultiplayerSyncState_3<crate::GlobalNamespace::StandardScoreSyncState, crate::GlobalNamespace::StandardScoreSyncState_Score, i32>>, scoreSyncManager: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider>);
            inst fn _ctor(multiplayerSyncState: __il::Gc<crate::GlobalNamespace::MultiplayerSyncState_3<crate::GlobalNamespace::StandardScoreSyncState, crate::GlobalNamespace::StandardScoreSyncState_Score, i32>>, scoreSyncManager: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider>) = ".ctor";
            inst fn get_isActiveOrFinished() -> bool;
            inst fn get_isConnected() -> bool;
            inst fn get_isFailed() -> bool;
            inst fn get_isMe() -> bool;
            inst fn get_lastScoreTime() -> i64;
            inst fn get_offsetSyncTime() -> i64;
            inst fn get_score() -> i32;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_wasActiveAtLevelStart() -> bool;
        }
    }
}
