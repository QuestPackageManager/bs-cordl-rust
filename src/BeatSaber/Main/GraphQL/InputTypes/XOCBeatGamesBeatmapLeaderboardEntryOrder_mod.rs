use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Main+GraphQL+InputTypes+XOCBeatGamesBeatmapLeaderboardEntryOrder"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.InputTypes", "XOCBeatGamesBeatmapLeaderboardEntryOrder", feature = "BeatSaber+Main+GraphQL+InputTypes+XOCBeatGamesBeatmapLeaderboardEntryOrder")]
    class XOCBeatGamesBeatmapLeaderboardEntryOrder: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Main::GraphQL::InputTypes::IXOCBeatGamesBeatmapLeaderboardEntryOrder,
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLInputObject,
        }
        fields {
            pub _params: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn GetParams() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_By(value: crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesBeatmapLeaderboardEntryOrderBySubject);
            inst fn set_Desc(value: crate::System::Nullable_1<bool>);
        }
    }
}
