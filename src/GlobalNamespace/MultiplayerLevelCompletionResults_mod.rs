use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLevelCompletionResults")]
cordl_type! {
    #[il2cpp("", "MultiplayerLevelCompletionResults", feature = "MultiplayerLevelCompletionResults")]
    class MultiplayerLevelCompletionResults: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::Utils::INetImmutableSerializable,
            crate::LiteNetLib::Utils::INetImmutableSerializable_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>,
            crate::System::IComparable,
        }
        fields {
            pub _playerLevelEndState: crate::GlobalNamespace::MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndState,
            pub _playerLevelEndReason: crate::GlobalNamespace::MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndReason,
            pub _levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>,
        }
        types {
            #[cfg(feature = "MultiplayerLevelCompletionResults+MultiplayerPlayerLevelEndReason")]
            pub MultiplayerPlayerLevelEndReason = crate::GlobalNamespace::MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndReason;
            #[cfg(feature = "MultiplayerLevelCompletionResults+MultiplayerPlayerLevelEndState")]
            pub MultiplayerPlayerLevelEndState = crate::GlobalNamespace::MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndState;
        }
        methods {
            inst fn CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>;
            static fn HasAnyResult(playerLevelEndState: crate::GlobalNamespace::MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndState) -> bool;
            ctor fn New_0();
            ctor fn New_MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndState_MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndReason_LevelCompletionResults1(playerLevelEndState: crate::GlobalNamespace::MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndState, playerLevelEndReason: crate::GlobalNamespace::MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndReason, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndState_MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndReason_LevelCompletionResults1(playerLevelEndState: crate::GlobalNamespace::MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndState, playerLevelEndReason: crate::GlobalNamespace::MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndReason, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>) = ".ctor";
            inst fn get_failedOrGivenUp() -> bool;
            inst fn get_hasAnyResults() -> bool;
            inst fn get_levelCompletionResults() -> __il::Gc<crate::GlobalNamespace::LevelCompletionResults>;
            inst fn get_playerLevelEndReason() -> crate::GlobalNamespace::MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndReason;
            inst fn get_playerLevelEndState() -> crate::GlobalNamespace::MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndState;
            inst fn get_songWasFinished() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerLevelCompletionResults+MultiplayerPlayerLevelEndReason")]
cordl_type! {
    #[il2cpp("", "MultiplayerLevelCompletionResults/MultiplayerPlayerLevelEndReason")]
    enum MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndReason: i32 {
        Cleared = 0i32,
        ConnectedAfterLevelEnded = 7i32,
        Failed = 1i32,
        GivenUp = 2i32,
        HostEndedLevel = 4i32,
        Quit = 3i32,
        StartupFailed = 6i32,
        WasInactive = 5i32,
    }
}
#[cfg(feature = "cordl_class_MultiplayerLevelCompletionResults+MultiplayerPlayerLevelEndState")]
cordl_type! {
    #[il2cpp("", "MultiplayerLevelCompletionResults/MultiplayerPlayerLevelEndState")]
    enum MultiplayerLevelCompletionResults_MultiplayerPlayerLevelEndState: i32 {
        NotFinished = 1i32,
        NotStarted = 2i32,
        SongFinished = 0i32,
    }
}
