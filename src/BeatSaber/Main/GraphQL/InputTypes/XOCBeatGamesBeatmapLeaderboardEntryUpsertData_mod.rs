use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Main+GraphQL+InputTypes+XOCBeatGamesBeatmapLeaderboardEntryUpsertData"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.InputTypes", "XOCBeatGamesBeatmapLeaderboardEntryUpsertData", feature = "BeatSaber+Main+GraphQL+InputTypes+XOCBeatGamesBeatmapLeaderboardEntryUpsertData")]
    class XOCBeatGamesBeatmapLeaderboardEntryUpsertData: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Main::GraphQL::InputTypes::IXOCBeatGamesBeatmapLeaderboardEntryUpsertData,
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLInputObject,
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLInputSupportsClientMutationId,
        }
        fields {
            pub _params: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn GetParams() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_AccuracyScore(value: crate::System::Nullable_1<i64>);
            inst fn set_BadCutsCount(value: i64);
            inst fn set_Characteristic(value: crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesBeatmapCharacteristic);
            inst fn set_ClientMutationId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ClientSongId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_CutAngle(value: crate::System::Nullable_1<i64>);
            inst fn set_Difficulty(value: crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesBeatmapDifficulty);
            inst fn set_MaxPerfectCombo(value: crate::System::Nullable_1<i64>);
            inst fn set_MissedCutsCount(value: i64);
            inst fn set_ModifierMask(value: i64);
            inst fn set_PausesCount(value: crate::System::Nullable_1<i64>);
            inst fn set_Score(value: i64);
            inst fn set_SwingScore(value: crate::System::Nullable_1<i64>);
            inst fn set_User(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
