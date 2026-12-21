use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Main+GraphQL+InputTypes+IXOCBeatGamesBeatmapLeaderboardEntryUpsertData"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.InputTypes", "IXOCBeatGamesBeatmapLeaderboardEntryUpsertData", feature = "BeatSaber+Main+GraphQL+InputTypes+IXOCBeatGamesBeatmapLeaderboardEntryUpsertData")]
    interface IXOCBeatGamesBeatmapLeaderboardEntryUpsertData {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLInputObject,
        }
        methods {
            virtual(0) fn set_AccuracyScore(value: crate::System::Nullable_1<i64>);
            virtual(1) fn set_BadCutsCount(value: i64);
            virtual(2) fn set_Characteristic(value: crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesBeatmapCharacteristic);
            virtual(3) fn set_ClientMutationId(value: __il::Gc<__il::Il2CppString>);
            virtual(4) fn set_ClientSongId(value: __il::Gc<__il::Il2CppString>);
            virtual(5) fn set_CutAngle(value: crate::System::Nullable_1<i64>);
            virtual(6) fn set_Difficulty(value: crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesBeatmapDifficulty);
            virtual(7) fn set_MaxPerfectCombo(value: crate::System::Nullable_1<i64>);
            virtual(8) fn set_MissedCutsCount(value: i64);
            virtual(9) fn set_ModifierMask(value: i64);
            virtual(10) fn set_PausesCount(value: crate::System::Nullable_1<i64>);
            virtual(11) fn set_Score(value: i64);
            virtual(12) fn set_SwingScore(value: crate::System::Nullable_1<i64>);
            virtual(13) fn set_User(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
