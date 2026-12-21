use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+Leaderboards+BeatLeaderboards")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.Leaderboards", "BeatLeaderboards", feature = "BeatSaber+Main+Leaderboards+BeatLeaderboards")]
    class BeatLeaderboards: __il::Il2CppObject {
        implements {
            crate::Zenject::IInitializable,
            crate::Zenject::ITickable,
        }
        fields {
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>,
            pub _state: crate::BeatSaber::Main::Leaderboards::BeatLeaderboardsState,
            pub _userId: __il::Gc<__il::Il2CppString>,
            pub _graphQLClient: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClient>,
            pub _initializationTask: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        types {
            #[cfg(feature = "BeatSaber+Main+Leaderboards+BeatLeaderboards+FetchLeaderboardTypeFunction")]
            pub FetchLeaderboardTypeFunction = crate::BeatSaber::Main::Leaderboards::BeatLeaderboards_FetchLeaderboardTypeFunction;
        }
        methods {
            inst fn GetLeaderboardAroundMeAsync(key: crate::GlobalNamespace::BeatmapKey, modifiers: crate::GlobalNamespace::GameplayModifierMask) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel>>>>>;
            inst fn GetLeaderboardAsync(fetchLeaderboard: __il::Gc<crate::BeatSaber::Main::Leaderboards::BeatLeaderboards_FetchLeaderboardTypeFunction>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel>>>>>;
            inst fn GetLeaderboardFriendsAsync(key: crate::GlobalNamespace::BeatmapKey, modifiers: crate::GlobalNamespace::GameplayModifierMask) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel>>>>>;
            inst fn GetLeaderboardTopNAsync(key: crate::GlobalNamespace::BeatmapKey, modifiers: crate::GlobalNamespace::GameplayModifierMask) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel>>>>>;
            inst fn InitializeAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn SubmitLeaderboardEntryAsync(results: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, beatmapKey: crate::GlobalNamespace::BeatmapKey, modifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Zenject_IInitializable_Initialize() = "Zenject.IInitializable.Initialize";
            inst fn Zenject_ITickable_Tick() = "Zenject.ITickable.Tick";
            inst fn _ctor() = ".ctor";
            inst fn get_state() -> crate::BeatSaber::Main::Leaderboards::BeatLeaderboardsState;
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Main+Leaderboards+BeatLeaderboards+FetchLeaderboardTypeFunction"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.Leaderboards", "BeatLeaderboards/FetchLeaderboardTypeFunction", feature = "BeatSaber+Main+Leaderboards+BeatLeaderboards+FetchLeaderboardTypeFunction")]
    class BeatLeaderboards_FetchLeaderboardTypeFunction: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel>>>>>;
            virtual(13) fn Invoke() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel>>>>>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
