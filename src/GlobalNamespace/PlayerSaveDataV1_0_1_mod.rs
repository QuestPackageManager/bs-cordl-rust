use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1", feature = "PlayerSaveDataV1_0_1")]
    class PlayerSaveDataV1_0_1: __il::Il2CppObject {
        fields {
            pub version: __il::Gc<__il::Il2CppString>,
            pub localPlayers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_LocalPlayer>>>,
            pub guestPlayers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_GuestPlayer>>>,
            pub lastSelectedBeatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
        }
        consts {
            kCurrentVersion: &'static str = "";
            kDefaulLastSelectedBeatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty = <crate::GlobalNamespace::BeatmapDifficulty>::Normal;
        }
        types {
            #[cfg(feature = "PlayerSaveDataV1_0_1+AchievementsData")]
            pub AchievementsData = crate::GlobalNamespace::PlayerSaveDataV1_0_1_AchievementsData;
            #[cfg(feature = "PlayerSaveDataV1_0_1+GameplayModifiers")]
            pub GameplayModifiers = crate::GlobalNamespace::PlayerSaveDataV1_0_1_GameplayModifiers;
            #[cfg(feature = "PlayerSaveDataV1_0_1+GuestPlayer")]
            pub GuestPlayer = crate::GlobalNamespace::PlayerSaveDataV1_0_1_GuestPlayer;
            #[cfg(feature = "PlayerSaveDataV1_0_1+LocalPlayer")]
            pub LocalPlayer = crate::GlobalNamespace::PlayerSaveDataV1_0_1_LocalPlayer;
            #[cfg(feature = "PlayerSaveDataV1_0_1+PlayerAllOverallStatsData")]
            pub PlayerAllOverallStatsData = crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerAllOverallStatsData;
            #[cfg(feature = "PlayerSaveDataV1_0_1+PlayerLevelStatsData")]
            pub PlayerLevelStatsData = crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerLevelStatsData;
            #[cfg(feature = "PlayerSaveDataV1_0_1+PlayerMissionStatsData")]
            pub PlayerMissionStatsData = crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerMissionStatsData;
            #[cfg(feature = "PlayerSaveDataV1_0_1+PlayerOverallStatsData")]
            pub PlayerOverallStatsData = crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerOverallStatsData;
            #[cfg(feature = "PlayerSaveDataV1_0_1+PlayerSpecificSettings")]
            pub PlayerSpecificSettings = crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerSpecificSettings;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1+AchievementsData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1/AchievementsData", feature = "PlayerSaveDataV1_0_1+AchievementsData")]
    class PlayerSaveDataV1_0_1_AchievementsData: __il::Il2CppObject {
        fields {
            pub unlockedAchievements: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub unlockedAchievementsToUpload: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1+GameplayModifiers")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1/GameplayModifiers", feature = "PlayerSaveDataV1_0_1+GameplayModifiers")]
    class PlayerSaveDataV1_0_1_GameplayModifiers: __il::Il2CppObject {
        fields {
            pub energyType: crate::GlobalNamespace::PlayerSaveDataV1_0_1_GameplayModifiers_EnergyType,
            pub noFail: bool,
            pub instaFail: bool,
            pub failOnSaberClash: bool,
            pub enabledObstacleType: crate::GlobalNamespace::PlayerSaveDataV1_0_1_GameplayModifiers_EnabledObstacleType,
            pub fastNotes: bool,
            pub strictAngles: bool,
            pub disappearingArrows: bool,
            pub noBombs: bool,
            pub songSpeed: crate::GlobalNamespace::PlayerSaveDataV1_0_1_GameplayModifiers_SongSpeed,
        }
        types {
            #[cfg(feature = "PlayerSaveDataV1_0_1+GameplayModifiers+EnabledObstacleType")]
            pub EnabledObstacleType = crate::GlobalNamespace::PlayerSaveDataV1_0_1_GameplayModifiers_EnabledObstacleType;
            #[cfg(feature = "PlayerSaveDataV1_0_1+GameplayModifiers+EnergyType")]
            pub EnergyType = crate::GlobalNamespace::PlayerSaveDataV1_0_1_GameplayModifiers_EnergyType;
            #[cfg(feature = "PlayerSaveDataV1_0_1+GameplayModifiers+SongSpeed")]
            pub SongSpeed = crate::GlobalNamespace::PlayerSaveDataV1_0_1_GameplayModifiers_SongSpeed;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1+GameplayModifiers+EnabledObstacleType")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1/GameplayModifiers/EnabledObstacleType")]
    enum PlayerSaveDataV1_0_1_GameplayModifiers_EnabledObstacleType: i32 {
        All = 0i32,
        FullHeightOnly = 1i32,
        None = 2i32,
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1+GameplayModifiers+EnergyType")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1/GameplayModifiers/EnergyType")]
    enum PlayerSaveDataV1_0_1_GameplayModifiers_EnergyType: i32 {
        Bar = 0i32,
        Battery = 1i32,
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1+GameplayModifiers+SongSpeed")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1/GameplayModifiers/SongSpeed")]
    enum PlayerSaveDataV1_0_1_GameplayModifiers_SongSpeed: i32 {
        Normal = 0i32,
        Faster = 1i32,
        Slower = 2i32,
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1+GuestPlayer")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1/GuestPlayer", feature = "PlayerSaveDataV1_0_1+GuestPlayer")]
    class PlayerSaveDataV1_0_1_GuestPlayer: __il::Il2CppObject {
        fields {
            pub playerName: __il::Gc<__il::Il2CppString>,
            pub playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerSpecificSettings>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1+LocalPlayer")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1/LocalPlayer", feature = "PlayerSaveDataV1_0_1+LocalPlayer")]
    class PlayerSaveDataV1_0_1_LocalPlayer: __il::Il2CppObject {
        fields {
            pub playerId: __il::Gc<__il::Il2CppString>,
            pub playerName: __il::Gc<__il::Il2CppString>,
            pub shouldShowTutorialPrompt: bool,
            pub gameplayModifiers: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_GameplayModifiers>,
            pub playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerSpecificSettings>,
            pub playerAllOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerAllOverallStatsData>,
            pub levelsStatsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerLevelStatsData>>>,
            pub missionsStatsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerMissionStatsData>>>,
            pub showedMissionHelpIds: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub achievementsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_AchievementsData>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1+PlayerAllOverallStatsData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1/PlayerAllOverallStatsData", feature = "PlayerSaveDataV1_0_1+PlayerAllOverallStatsData")]
    class PlayerSaveDataV1_0_1_PlayerAllOverallStatsData: __il::Il2CppObject {
        fields {
            pub campaignOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerOverallStatsData>,
            pub soloFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerOverallStatsData>,
            pub partyFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerOverallStatsData>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_PlayerSaveDataV1_0_1_PlayerOverallStatsData_PlayerSaveDataV1_0_1_PlayerOverallStatsData_PlayerSaveDataV1_0_1_PlayerOverallStatsData1(campaignOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerOverallStatsData>, soloFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerOverallStatsData>, partyFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerOverallStatsData>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_PlayerSaveDataV1_0_1_PlayerOverallStatsData_PlayerSaveDataV1_0_1_PlayerOverallStatsData_PlayerSaveDataV1_0_1_PlayerOverallStatsData1(campaignOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerOverallStatsData>, soloFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerOverallStatsData>, partyFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerOverallStatsData>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1+PlayerLevelStatsData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1/PlayerLevelStatsData", feature = "PlayerSaveDataV1_0_1+PlayerLevelStatsData")]
    class PlayerSaveDataV1_0_1_PlayerLevelStatsData: __il::Il2CppObject {
        fields {
            pub levelId: __il::Gc<__il::Il2CppString>,
            pub difficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub highScore: i32,
            pub maxCombo: i32,
            pub fullCombo: bool,
            pub maxRank: crate::GlobalNamespace::RankModel_Rank,
            pub validScore: bool,
            pub playCount: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1+PlayerMissionStatsData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1/PlayerMissionStatsData", feature = "PlayerSaveDataV1_0_1+PlayerMissionStatsData")]
    class PlayerSaveDataV1_0_1_PlayerMissionStatsData: __il::Il2CppObject {
        fields {
            pub missionId: __il::Gc<__il::Il2CppString>,
            pub cleared: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1+PlayerOverallStatsData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1/PlayerOverallStatsData", feature = "PlayerSaveDataV1_0_1+PlayerOverallStatsData")]
    class PlayerSaveDataV1_0_1_PlayerOverallStatsData: __il::Il2CppObject {
        fields {
            pub goodCutsCount: i32,
            pub badCutsCount: i32,
            pub missedCutsCount: i32,
            pub totalScore: i64,
            pub playedLevelsCount: i32,
            pub cleardLevelsCount: i32,
            pub failedLevelsCount: i32,
            pub fullComboCount: i32,
            pub timePlayed: f32,
            pub handDistanceTravelled: i32,
            pub cummulativeCutScoreWithoutMultiplier: i64,
        }
        methods {
            ctor fn New_0();
            ctor fn New_i32_i32_i32_i64_i32_i32_i32_i32_f32_i32_i64_1(goodCutsCount: i32, badCutsCount: i32, missedCutsCount: i32, totalScore: i64, playedLevelsCount: i32, cleardLevelsCount: i32, failedLevelsCount: i32, fullComboCount: i32, timePlayed: f32, handDistanceTravelled: i32, cummulativeCutScoreWithoutMultiplier: i64);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_i32_i32_i64_i32_i32_i32_i32_f32_i32_i64_1(goodCutsCount: i32, badCutsCount: i32, missedCutsCount: i32, totalScore: i64, playedLevelsCount: i32, cleardLevelsCount: i32, failedLevelsCount: i32, fullComboCount: i32, timePlayed: f32, handDistanceTravelled: i32, cummulativeCutScoreWithoutMultiplier: i64) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataV1_0_1+PlayerSpecificSettings")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataV1_0_1/PlayerSpecificSettings", feature = "PlayerSaveDataV1_0_1+PlayerSpecificSettings")]
    class PlayerSaveDataV1_0_1_PlayerSpecificSettings: __il::Il2CppObject {
        fields {
            pub staticLights: bool,
            pub leftHanded: bool,
            pub swapColors: bool,
            pub playerHeight: f32,
            pub disableSFX: bool,
            pub reduceDebris: bool,
            pub advancedHud: bool,
            pub noTextsAndHuds: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
