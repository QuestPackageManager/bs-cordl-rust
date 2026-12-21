use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Main+GraphQL+InputTypes+IXOCBeatGamesBeatmapLeaderboardEntryOrder"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.InputTypes", "IXOCBeatGamesBeatmapLeaderboardEntryOrder", feature = "BeatSaber+Main+GraphQL+InputTypes+IXOCBeatGamesBeatmapLeaderboardEntryOrder")]
    interface IXOCBeatGamesBeatmapLeaderboardEntryOrder {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLInputObject,
        }
        methods {
            virtual(0) fn set_By(value: crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesBeatmapLeaderboardEntryOrderBySubject);
            virtual(1) fn set_Desc(value: crate::System::Nullable_1<bool>);
        }
    }
}
