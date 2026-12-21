use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+GameAnalyticsBeatmapLevelData"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "GameAnalyticsBeatmapLevelData", feature = "BeatSaber+Analytics+Gameplay+EventSenders+GameAnalyticsBeatmapLevelData")]
    class GameAnalyticsBeatmapLevelData: __il::Il2CppObject {
        fields {
            pub gameMode: __il::Gc<__il::Il2CppString>,
            pub levelID: __il::Gc<__il::Il2CppString>,
            pub difficulty: __il::Gc<__il::Il2CppString>,
            pub characteristic: __il::Gc<__il::Il2CppString>,
            pub missionID: __il::Gc<__il::Il2CppString>,
            pub practiceSettings: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapPracticeSettings>,
            pub gameplayModifiers: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsGameplayModifiers>,
            pub environmentName: __il::Gc<__il::Il2CppString>,
            pub isEnvironmentOverride: bool,
        }
        methods {
            ctor fn New(gameMode: __il::Gc<__il::Il2CppString>, levelID: __il::Gc<__il::Il2CppString>, difficulty: __il::Gc<__il::Il2CppString>, characteristic: __il::Gc<__il::Il2CppString>, missionID: __il::Gc<__il::Il2CppString>, practiceSettings: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapPracticeSettings>, gameplayModifiers: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsGameplayModifiers>, environmentName: __il::Gc<__il::Il2CppString>, isEnvironmentOverride: bool);
            inst fn _ctor(gameMode: __il::Gc<__il::Il2CppString>, levelID: __il::Gc<__il::Il2CppString>, difficulty: __il::Gc<__il::Il2CppString>, characteristic: __il::Gc<__il::Il2CppString>, missionID: __il::Gc<__il::Il2CppString>, practiceSettings: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapPracticeSettings>, gameplayModifiers: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsGameplayModifiers>, environmentName: __il::Gc<__il::Il2CppString>, isEnvironmentOverride: bool) = ".ctor";
        }
    }
}
