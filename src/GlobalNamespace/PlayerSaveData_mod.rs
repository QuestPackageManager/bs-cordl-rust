use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerSaveData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData", feature = "PlayerSaveData")]
    class PlayerSaveData: crate::GlobalNamespace::VersionSaveData {
        fields {
            pub localPlayers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSaveData_LocalPlayer>>>,
            pub guestPlayers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSaveData_GuestPlayer>>>,
        }
        consts {
            kCurrentVersion: &'static str = "2.0.29";
        }
        types {
            #[cfg(feature = "PlayerSaveData+ColorOverrideType")]
            pub ColorOverrideType = crate::GlobalNamespace::PlayerSaveData_ColorOverrideType;
            #[cfg(feature = "PlayerSaveData+ColorScheme")]
            pub ColorScheme = crate::GlobalNamespace::PlayerSaveData_ColorScheme;
            #[cfg(feature = "PlayerSaveData+ColorSchemesSettings")]
            pub ColorSchemesSettings = crate::GlobalNamespace::PlayerSaveData_ColorSchemesSettings;
            #[cfg(feature = "PlayerSaveData+GameplayModifiers")]
            pub GameplayModifiers = crate::GlobalNamespace::PlayerSaveData_GameplayModifiers;
            #[cfg(feature = "PlayerSaveData+GuestPlayer")]
            pub GuestPlayer = crate::GlobalNamespace::PlayerSaveData_GuestPlayer;
            #[cfg(feature = "PlayerSaveData+LocalPlayer")]
            pub LocalPlayer = crate::GlobalNamespace::PlayerSaveData_LocalPlayer;
            #[cfg(feature = "PlayerSaveData+MultiplayerModeSettings")]
            pub MultiplayerModeSettings = crate::GlobalNamespace::PlayerSaveData_MultiplayerModeSettings;
            #[cfg(feature = "PlayerSaveData+OverrideEnvironmentSettings")]
            pub OverrideEnvironmentSettings = crate::GlobalNamespace::PlayerSaveData_OverrideEnvironmentSettings;
            #[cfg(feature = "PlayerSaveData+PlayerAgreementsData")]
            pub PlayerAgreementsData = crate::GlobalNamespace::PlayerSaveData_PlayerAgreementsData;
            #[cfg(feature = "PlayerSaveData+PlayerAllOverallStatsData")]
            pub PlayerAllOverallStatsData = crate::GlobalNamespace::PlayerSaveData_PlayerAllOverallStatsData;
            #[cfg(feature = "PlayerSaveData+PlayerLevelStatsData")]
            pub PlayerLevelStatsData = crate::GlobalNamespace::PlayerSaveData_PlayerLevelStatsData;
            #[cfg(feature = "PlayerSaveData+PlayerMissionStatsData")]
            pub PlayerMissionStatsData = crate::GlobalNamespace::PlayerSaveData_PlayerMissionStatsData;
            #[cfg(feature = "PlayerSaveData+PlayerOverallStatsData")]
            pub PlayerOverallStatsData = crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData;
            #[cfg(feature = "PlayerSaveData+PlayerSensitivityFlagSaveData")]
            pub PlayerSensitivityFlagSaveData = crate::GlobalNamespace::PlayerSaveData_PlayerSensitivityFlagSaveData;
            #[cfg(feature = "PlayerSaveData+PlayerSpecificSettings")]
            pub PlayerSpecificSettings = crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings;
            #[cfg(feature = "PlayerSaveData+PracticeSettings")]
            pub PracticeSettings = crate::GlobalNamespace::PlayerSaveData_PracticeSettings;
            #[cfg(feature = "PlayerSaveData+PromoCounterData")]
            pub PromoCounterData = crate::GlobalNamespace::PlayerSaveData_PromoCounterData;
            #[cfg(feature = "PlayerSaveData+UserAgeCategorySaveData")]
            pub UserAgeCategorySaveData = crate::GlobalNamespace::PlayerSaveData_UserAgeCategorySaveData;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+ColorOverrideType")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/ColorOverrideType")]
    enum PlayerSaveData_ColorOverrideType: i32 {
        All = 0i32,
        NotesOnly = 1i32,
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+ColorScheme")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/ColorScheme", feature = "PlayerSaveData+ColorScheme")]
    class PlayerSaveData_ColorScheme: __il::Il2CppObject {
        fields {
            pub colorSchemeId: __il::Gc<__il::Il2CppString>,
            pub saberAColor: crate::UnityEngine::Color,
            pub saberBColor: crate::UnityEngine::Color,
            pub environmentColor0: crate::UnityEngine::Color,
            pub environmentColor1: crate::UnityEngine::Color,
            pub obstaclesColor: crate::UnityEngine::Color,
            pub environmentColor0Boost: crate::UnityEngine::Color,
            pub environmentColor1Boost: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New(colorSchemeId: __il::Gc<__il::Il2CppString>, saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, obstaclesColor: crate::UnityEngine::Color, environmentColor0: crate::UnityEngine::Color, environmentColor1: crate::UnityEngine::Color, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color);
            inst fn _ctor(colorSchemeId: __il::Gc<__il::Il2CppString>, saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, obstaclesColor: crate::UnityEngine::Color, environmentColor0: crate::UnityEngine::Color, environmentColor1: crate::UnityEngine::Color, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+ColorSchemesSettings")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/ColorSchemesSettings", feature = "PlayerSaveData+ColorSchemesSettings")]
    class PlayerSaveData_ColorSchemesSettings: __il::Il2CppObject {
        fields {
            pub overrideDefaultColors: bool,
            pub selectedColorSchemeId: __il::Gc<__il::Il2CppString>,
            pub colorOverrideType: crate::GlobalNamespace::PlayerSaveData_ColorOverrideType,
            pub colorSchemes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSaveData_ColorScheme>>>,
        }
        methods {
            ctor fn New(overrideDefaultColors: bool, selectedColorSchemeId: __il::Gc<__il::Il2CppString>, colorOverrideType: crate::GlobalNamespace::PlayerSaveData_ColorOverrideType, colorSchemes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSaveData_ColorScheme>>>);
            inst fn _ctor(overrideDefaultColors: bool, selectedColorSchemeId: __il::Gc<__il::Il2CppString>, colorOverrideType: crate::GlobalNamespace::PlayerSaveData_ColorOverrideType, colorSchemes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSaveData_ColorScheme>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+GameplayModifiers")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/GameplayModifiers", feature = "PlayerSaveData+GameplayModifiers")]
    class PlayerSaveData_GameplayModifiers: __il::Il2CppObject {
        fields {
            pub energyType: crate::GlobalNamespace::PlayerSaveData_GameplayModifiers_EnergyType,
            pub noFailOn0Energy: bool,
            pub instaFail: bool,
            pub failOnSaberClash: bool,
            pub enabledObstacleType: crate::GlobalNamespace::PlayerSaveData_GameplayModifiers_EnabledObstacleType,
            pub fastNotes: bool,
            pub strictAngles: bool,
            pub disappearingArrows: bool,
            pub ghostNotes: bool,
            pub noBombs: bool,
            pub songSpeed: crate::GlobalNamespace::PlayerSaveData_GameplayModifiers_SongSpeed,
            pub noArrows: bool,
            pub proMode: bool,
            pub zenMode: bool,
            pub smallCubes: bool,
        }
        types {
            #[cfg(feature = "PlayerSaveData+GameplayModifiers+EnabledObstacleType")]
            pub EnabledObstacleType = crate::GlobalNamespace::PlayerSaveData_GameplayModifiers_EnabledObstacleType;
            #[cfg(feature = "PlayerSaveData+GameplayModifiers+EnergyType")]
            pub EnergyType = crate::GlobalNamespace::PlayerSaveData_GameplayModifiers_EnergyType;
            #[cfg(feature = "PlayerSaveData+GameplayModifiers+SongSpeed")]
            pub SongSpeed = crate::GlobalNamespace::PlayerSaveData_GameplayModifiers_SongSpeed;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+GameplayModifiers+EnabledObstacleType")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/GameplayModifiers/EnabledObstacleType")]
    enum PlayerSaveData_GameplayModifiers_EnabledObstacleType: i32 {
        All = 0i32,
        FullHeightOnly = 1i32,
        None = 2i32,
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+GameplayModifiers+EnergyType")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/GameplayModifiers/EnergyType")]
    enum PlayerSaveData_GameplayModifiers_EnergyType: i32 {
        Bar = 0i32,
        Battery = 1i32,
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+GameplayModifiers+SongSpeed")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/GameplayModifiers/SongSpeed")]
    enum PlayerSaveData_GameplayModifiers_SongSpeed: i32 {
        Faster = 1i32,
        Normal = 0i32,
        Slower = 2i32,
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+GuestPlayer")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/GuestPlayer", feature = "PlayerSaveData+GuestPlayer")]
    class PlayerSaveData_GuestPlayer: __il::Il2CppObject {
        fields {
            pub playerName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+LocalPlayer")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/LocalPlayer", feature = "PlayerSaveData+LocalPlayer")]
    class PlayerSaveData_LocalPlayer: __il::Il2CppObject {
        fields {
            pub playerId: __il::Gc<__il::Il2CppString>,
            pub playerName: __il::Gc<__il::Il2CppString>,
            pub shouldShowTutorialPrompt: bool,
            pub shouldShow360Warning: bool,
            pub agreedToEula: bool,
            pub didSelectLanguage: bool,
            pub agreedToMultiplayerDisclaimer: bool,
            pub didSelectRegionVersion: i32,
            pub selectedAvatarSystemTypeId: __il::Gc<__il::Il2CppString>,
            pub playerAgreements: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerAgreementsData>,
            pub lastSelectedBeatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub lastSelectedBeatmapCharacteristicName: __il::Gc<__il::Il2CppString>,
            pub gameplayModifiers: __il::Gc<crate::GlobalNamespace::PlayerSaveData_GameplayModifiers>,
            pub playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings>,
            pub practiceSettings: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PracticeSettings>,
            pub playerAllOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerAllOverallStatsData>,
            pub levelsStatsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerLevelStatsData>>>,
            pub missionsStatsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerMissionStatsData>>>,
            pub showedMissionHelpIds: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub colorSchemesSettings: __il::Gc<crate::GlobalNamespace::PlayerSaveData_ColorSchemesSettings>,
            pub overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::PlayerSaveData_OverrideEnvironmentSettings>,
            pub favoritesLevelIds: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub multiplayerModeSettings: __il::Gc<crate::GlobalNamespace::PlayerSaveData_MultiplayerModeSettings>,
            pub currentDlcPromoDisplayCount: i32,
            pub currentDlcPromoId: __il::Gc<__il::Il2CppString>,
            pub userAgeCategory: crate::GlobalNamespace::PlayerSaveData_UserAgeCategorySaveData,
            pub desiredSensitivityFlag: crate::GlobalNamespace::PlayerSaveData_PlayerSensitivityFlagSaveData,
            pub promoCounters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSaveData_PromoCounterData>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+MultiplayerModeSettings")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/MultiplayerModeSettings", feature = "PlayerSaveData+MultiplayerModeSettings")]
    class PlayerSaveData_MultiplayerModeSettings: __il::Il2CppObject {
        fields {
            pub createServerNumberOfPlayers: i32,
            pub quickPlayDifficulty: __il::Gc<__il::Il2CppString>,
            pub quickPlaySongPackMask: __il::Gc<__il::Il2CppArray<u8>>,
            pub quickPlaySongPackMaskSerializedName: __il::Gc<__il::Il2CppString>,
            pub quickPlayEnableLevelSelection: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+OverrideEnvironmentSettings")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/OverrideEnvironmentSettings", feature = "PlayerSaveData+OverrideEnvironmentSettings")]
    class PlayerSaveData_OverrideEnvironmentSettings: __il::Il2CppObject {
        fields {
            pub overrideEnvironments: bool,
            pub overrideNormalEnvironmentName: __il::Gc<__il::Il2CppString>,
            pub override360EnvironmentName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+PlayerAgreementsData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/PlayerAgreementsData", feature = "PlayerSaveData+PlayerAgreementsData")]
    class PlayerSaveData_PlayerAgreementsData: __il::Il2CppObject {
        fields {
            pub eulaVersion: i32,
            pub privacyPolicyVersion: i32,
            pub privacyPolicyNoticeVersion: i32,
            pub healthAndSafetyVersion: i32,
            pub playerSensitivityFlagVersion: i32,
            pub endOfLifeVersion: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+PlayerAllOverallStatsData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/PlayerAllOverallStatsData", feature = "PlayerSaveData+PlayerAllOverallStatsData")]
    class PlayerSaveData_PlayerAllOverallStatsData: __il::Il2CppObject {
        fields {
            pub campaignOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>,
            pub soloFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>,
            pub partyFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>,
            pub onlinePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_PlayerSaveData_PlayerOverallStatsData_PlayerSaveData_PlayerOverallStatsData_PlayerSaveData_PlayerOverallStatsData_PlayerSaveData_PlayerOverallStatsData1(campaignOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>, soloFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>, partyFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>, onlinePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_PlayerSaveData_PlayerOverallStatsData_PlayerSaveData_PlayerOverallStatsData_PlayerSaveData_PlayerOverallStatsData_PlayerSaveData_PlayerOverallStatsData1(campaignOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>, soloFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>, partyFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>, onlinePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+PlayerLevelStatsData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/PlayerLevelStatsData", feature = "PlayerSaveData+PlayerLevelStatsData")]
    class PlayerSaveData_PlayerLevelStatsData: __il::Il2CppObject {
        fields {
            pub levelId: __il::Gc<__il::Il2CppString>,
            pub difficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub beatmapCharacteristicName: __il::Gc<__il::Il2CppString>,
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
#[cfg(feature = "cordl_class_PlayerSaveData+PlayerMissionStatsData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/PlayerMissionStatsData", feature = "PlayerSaveData+PlayerMissionStatsData")]
    class PlayerSaveData_PlayerMissionStatsData: __il::Il2CppObject {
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
#[cfg(feature = "cordl_class_PlayerSaveData+PlayerOverallStatsData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/PlayerOverallStatsData", feature = "PlayerSaveData+PlayerOverallStatsData")]
    class PlayerSaveData_PlayerOverallStatsData: __il::Il2CppObject {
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
            ctor fn New_i32_i32_i32_i64_i32_i32_i32_i32_f32_i32_i64_1(goodCutsCount: i32, badCutsCount: i32, missedCutsCount: i32, totalScore: i64, playedLevelsCount: i32, clearedLevelsCount: i32, failedLevelsCount: i32, fullComboCount: i32, timePlayed: f32, handDistanceTravelled: i32, cumulativeCutScoreWithoutMultiplier: i64);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_i32_i32_i64_i32_i32_i32_i32_f32_i32_i64_1(goodCutsCount: i32, badCutsCount: i32, missedCutsCount: i32, totalScore: i64, playedLevelsCount: i32, clearedLevelsCount: i32, failedLevelsCount: i32, fullComboCount: i32, timePlayed: f32, handDistanceTravelled: i32, cumulativeCutScoreWithoutMultiplier: i64) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+PlayerSensitivityFlagSaveData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/PlayerSensitivityFlagSaveData")]
    enum PlayerSaveData_PlayerSensitivityFlagSaveData: i32 {
        Explicit = 3i32,
        Safe = 1i32,
        Themes = 2i32,
        Unknown = 0i32,
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+PlayerSpecificSettings")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/PlayerSpecificSettings", feature = "PlayerSaveData+PlayerSpecificSettings")]
    class PlayerSaveData_PlayerSpecificSettings: __il::Il2CppObject {
        fields {
            pub staticLights: bool,
            pub leftHanded: bool,
            pub playerHeight: f32,
            pub automaticPlayerHeight: bool,
            pub sfxVolume: f32,
            pub reduceDebris: bool,
            pub noTextsAndHuds: bool,
            pub advancedHud: bool,
            pub saberTrailIntensity: f32,
            pub _noteJumpDurationTypeSettingsSaveData: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_NoteJumpDurationTypeSettingsSaveData,
            pub noteJumpFixedDuration: f32,
            pub autoRestart: bool,
            pub noFailEffects: bool,
            pub noteJumpBeatOffset: f32,
            pub hideNoteSpawnEffect: bool,
            pub adaptiveSfx: bool,
            pub arcsHapticFeedback: bool,
            pub arcsVisibleSaveData: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_ArcVisibilityTypeSaveData,
            pub environmentEffectsFilterDefaultPreset: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData,
            pub environmentEffectsFilterExpertPlusPreset: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData,
            pub headsetHapticIntensity: f32,
        }
        types {
            #[cfg(feature = "PlayerSaveData+PlayerSpecificSettings+ArcVisibilityTypeSaveData")]
            pub ArcVisibilityTypeSaveData = crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_ArcVisibilityTypeSaveData;
            #[cfg(feature = "PlayerSaveData+PlayerSpecificSettings+EnvironmentEffectsFilterPresetSaveData")]
            pub EnvironmentEffectsFilterPresetSaveData = crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData;
            #[cfg(feature = "PlayerSaveData+PlayerSpecificSettings+NoteJumpDurationTypeSettingsSaveData")]
            pub NoteJumpDurationTypeSettingsSaveData = crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_NoteJumpDurationTypeSettingsSaveData;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+PlayerSpecificSettings+ArcVisibilityTypeSaveData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/PlayerSpecificSettings/ArcVisibilityTypeSaveData")]
    enum PlayerSaveData_PlayerSpecificSettings_ArcVisibilityTypeSaveData: i32 {
        High = 3i32,
        Low = 1i32,
        None = 0i32,
        Standard = 2i32,
    }
}
#[cfg(
    feature = "cordl_class_PlayerSaveData+PlayerSpecificSettings+EnvironmentEffectsFilterPresetSaveData"
)]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/PlayerSpecificSettings/EnvironmentEffectsFilterPresetSaveData")]
    enum PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData: i32 {
        AllEffects = 0i32,
        NoEffects = 10i32,
        StrobeFilter = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_PlayerSaveData+PlayerSpecificSettings+NoteJumpDurationTypeSettingsSaveData"
)]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/PlayerSpecificSettings/NoteJumpDurationTypeSettingsSaveData")]
    enum PlayerSaveData_PlayerSpecificSettings_NoteJumpDurationTypeSettingsSaveData: i32 {
        Dynamic = 0i32,
        Static = 1i32,
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+PracticeSettings")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/PracticeSettings", feature = "PlayerSaveData+PracticeSettings")]
    class PlayerSaveData_PracticeSettings: __il::Il2CppObject {
        fields {
            pub startSongTime: f32,
            pub songSpeedMul: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+PromoCounterData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/PromoCounterData", feature = "PlayerSaveData+PromoCounterData")]
    class PlayerSaveData_PromoCounterData: __il::Il2CppObject {
        fields {
            pub key: __il::Gc<__il::Il2CppString>,
            pub counter: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSaveData+UserAgeCategorySaveData")]
cordl_type! {
    #[il2cpp("", "PlayerSaveData/UserAgeCategorySaveData")]
    enum PlayerSaveData_UserAgeCategorySaveData: i32 {
        Adult = 3i32,
        Child = 1i32,
        Teen = 2i32,
        Unknown = 0i32,
    }
}
