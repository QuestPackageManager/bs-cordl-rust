use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerData")]
cordl_type! {
    #[il2cpp("", "PlayerData", feature = "PlayerData")]
    class PlayerData: __il::Il2CppObject {
        fields {
            pub _playerId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _playerName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _shouldShowTutorialPrompt_k__BackingField: bool,
            pub _shouldShow360Warning_k__BackingField: bool,
            pub _agreedToEula_k__BackingField: bool,
            pub _didSelectLanguage_k__BackingField: bool,
            pub _agreedToMultiplayerDisclaimer_k__BackingField: bool,
            pub _didSelectRegionVersion_k__BackingField: i32,
            pub _selectedAvatarSystemTypeId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _playerAgreements_k__BackingField: __il::Gc<crate::GlobalNamespace::PlayerAgreements>,
            pub _lastSelectedBeatmapDifficulty_k__BackingField: crate::GlobalNamespace::BeatmapDifficulty,
            pub _lastSelectedBeatmapCharacteristic_k__BackingField: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
            pub _gameplayModifiers_k__BackingField: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _playerSpecificSettings_k__BackingField: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
            pub _practiceSettings_k__BackingField: __il::Gc<crate::GlobalNamespace::PracticeSettings>,
            pub _playerAllOverallStatsData_k__BackingField: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData>,
            pub _levelsStatsData_k__BackingField: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::BeatmapKey, __il::Gc<crate::GlobalNamespace::PlayerLevelStatsData>>>,
            pub _missionsStatsData_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerMissionStatsData>>>,
            pub _showedMissionHelpIds_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _guestPlayerNames_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _colorSchemesSettings_k__BackingField: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>,
            pub _overrideEnvironmentSettings_k__BackingField: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>,
            pub _favoritesLevelIds_k__BackingField: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _multiplayerModeSettings_k__BackingField: __il::Gc<crate::GlobalNamespace::MultiplayerModeSettings>,
            pub _userAgeCategory_k__BackingField: crate::OculusStudios::Platform::Core::UserAgeCategory,
            pub _desiredSensitivityFlag_k__BackingField: crate::GlobalNamespace::PlayerSensitivityFlag,
            pub _currentDlcPromoDisplayCount_k__BackingField: i32,
            pub _currentDlcPromoId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _promoCounters_k__BackingField: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
            pub favoriteLevelsSetDidChangeEvent: __il::Gc<crate::System::Action>,
            pub didIncreaseNumberOfGameplaysEvent: __il::Gc<crate::System::Action>,
            pub gameplayModifiersDidChangeEvent: __il::Gc<crate::System::Action>,
        }
        consts {
            kCurrentRegionVersion: i32 = 1i32;
            kMaxGuestPlayers: i32 = 10i32;
        }
        methods {
            inst fn AddGuestPlayerName(guestPlayerName: __il::Gc<__il::Il2CppString>);
            inst fn AddLevelToFavorites(level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn DeleteAllGuestPlayers();
            inst fn DidSelectRegion() -> bool;
            inst fn GetOrCreatePlayerLevelStatsData_ByRef0(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::GlobalNamespace::PlayerLevelStatsData> = "GetOrCreatePlayerLevelStatsData";
            inst fn GetOrCreatePlayerLevelStatsData_Il2CppString_BeatmapDifficulty_BeatmapCharacteristicSO1(levelId: __il::Gc<__il::Il2CppString>, difficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>) -> __il::Gc<crate::GlobalNamespace::PlayerLevelStatsData> = "GetOrCreatePlayerLevelStatsData";
            inst fn GetOrCreatePlayerMissionStatsData(missionId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::PlayerMissionStatsData>;
            inst fn GetPromoClickCount(promoId: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetPromoCounter(counterKey: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetPromoDisplayCount(promoId: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn IncreaseNumberOfGameplays(playerLevelStats: __il::Gc<crate::GlobalNamespace::PlayerLevelStatsData>);
            inst fn IncreasePromoClickCount(promoId: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn IncreasePromoCounter(counterKey: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn IncreasePromoDisplayCount(promoId: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn IsLevelUserFavorite(level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) -> bool;
            inst fn Mark360WarningAsShown();
            inst fn MarkEulaAsAgreed();
            inst fn MarkHealthAndSafetyAsAgreed();
            inst fn MarkLanguageAsSelected();
            inst fn MarkMultiplayerDisclaimerAsAgreed();
            inst fn MarkPrivacyPolicyAsAgreed();
            inst fn MarkRegionAsSelected(version: i32);
            inst fn MarkTutorialAsShown();
            inst fn MissionHelpWasShowed(missionHelp: __il::Gc<crate::GlobalNamespace::MissionHelpSO>);
            ctor fn New_BeatmapCharacteristicSO_ColorSchemesSettings_OverrideEnvironmentSettings0(playerId: __il::Gc<__il::Il2CppString>, playerName: __il::Gc<__il::Il2CppString>, lastSelectedBeatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, colorSchemesSettings: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>, overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>);
            ctor fn New__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool_i32_Il2CppString_PlayerAgreements_BeatmapDifficulty_BeatmapCharacteristicSO_GameplayModifiers_PlayerSpecificSettings_PracticeSettings_PlayerAllOverallStatsData_List_1_List_1_List_1_List_1_ColorSchemesSettings_OverrideEnvironmentSettings_List_1_MultiplayerModeSettings_i32_Il2CppString_UserAgeCategory_PlayerSensitivityFlag_List_1_1(playerId: __il::Gc<__il::Il2CppString>, playerName: __il::Gc<__il::Il2CppString>, shouldShowTutorialPrompt: bool, shouldShow360Warning: bool, agreedToEula: bool, didSelectLanguage: bool, agreedToMultiplayerDisclaimer: bool, didSelectRegionVersion: i32, selectedAvatarSystemTypeId: __il::Gc<__il::Il2CppString>, playerAgreements: __il::Gc<crate::GlobalNamespace::PlayerAgreements>, lastSelectedBeatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, lastSelectedBeatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, playerAllOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData>, levelsStatsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerLevelStatsData>>>, missionsStatsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerMissionStatsData>>>, showedMissionHelpIds: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, guestPlayerNames: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, colorSchemesSettings: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>, overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>, favoritesLevelIds: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, multiplayerModeSettings: __il::Gc<crate::GlobalNamespace::MultiplayerModeSettings>, currentDlcPromoDisplayCount: i32, currentDlcPromoId: __il::Gc<__il::Il2CppString>, userAgeCategory: crate::OculusStudios::Platform::Core::UserAgeCategory, desiredSensitivityFlag: crate::GlobalNamespace::PlayerSensitivityFlag, promoCounters: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, i32>>>);
            inst fn RemoveLevelFromFavorites(level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn SelectAvatarSystemTypeId(selectedAvatarSystemTypeId: __il::Gc<__il::Il2CppString>);
            inst fn SetGameplayModifiers(newGameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn SetLastSelectedBeatmapCharacteristic(beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>);
            inst fn SetLastSelectedBeatmapDifficulty(beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty);
            inst fn SetMultiplayerModeSettings(multiplayerModeSettings: __il::Gc<crate::GlobalNamespace::MultiplayerModeSettings>);
            inst fn SetPlayerSpecificSettings(newPlayerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>);
            inst fn ShouldForceApplySensitivity() -> bool;
            inst fn TryGetPlayerLevelStatsData(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::GlobalNamespace::PlayerLevelStatsData>;
            inst fn WasMissionHelpShowed(missionHelp: __il::Gc<crate::GlobalNamespace::MissionHelpSO>) -> bool;
            inst fn _ctor_BeatmapCharacteristicSO_ColorSchemesSettings_OverrideEnvironmentSettings0(playerId: __il::Gc<__il::Il2CppString>, playerName: __il::Gc<__il::Il2CppString>, lastSelectedBeatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, colorSchemesSettings: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>, overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool_i32_Il2CppString_PlayerAgreements_BeatmapDifficulty_BeatmapCharacteristicSO_GameplayModifiers_PlayerSpecificSettings_PracticeSettings_PlayerAllOverallStatsData_List_1_List_1_List_1_List_1_ColorSchemesSettings_OverrideEnvironmentSettings_List_1_MultiplayerModeSettings_i32_Il2CppString_UserAgeCategory_PlayerSensitivityFlag_List_1_1(playerId: __il::Gc<__il::Il2CppString>, playerName: __il::Gc<__il::Il2CppString>, shouldShowTutorialPrompt: bool, shouldShow360Warning: bool, agreedToEula: bool, didSelectLanguage: bool, agreedToMultiplayerDisclaimer: bool, didSelectRegionVersion: i32, selectedAvatarSystemTypeId: __il::Gc<__il::Il2CppString>, playerAgreements: __il::Gc<crate::GlobalNamespace::PlayerAgreements>, lastSelectedBeatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, lastSelectedBeatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, playerAllOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData>, levelsStatsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerLevelStatsData>>>, missionsStatsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerMissionStatsData>>>, showedMissionHelpIds: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, guestPlayerNames: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, colorSchemesSettings: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>, overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>, favoritesLevelIds: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, multiplayerModeSettings: __il::Gc<crate::GlobalNamespace::MultiplayerModeSettings>, currentDlcPromoDisplayCount: i32, currentDlcPromoId: __il::Gc<__il::Il2CppString>, userAgeCategory: crate::OculusStudios::Platform::Core::UserAgeCategory, desiredSensitivityFlag: crate::GlobalNamespace::PlayerSensitivityFlag, promoCounters: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, i32>>>) = ".ctor";
            inst fn add_didIncreaseNumberOfGameplaysEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_favoriteLevelsSetDidChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_gameplayModifiersDidChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_agreedToEula() -> bool;
            inst fn get_agreedToMultiplayerDisclaimer() -> bool;
            inst fn get_colorSchemesSettings() -> __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>;
            inst fn get_currentDlcPromoDisplayCount() -> i32;
            inst fn get_currentDlcPromoId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_desiredSensitivityFlag() -> crate::GlobalNamespace::PlayerSensitivityFlag;
            inst fn get_didSelectLanguage() -> bool;
            inst fn get_didSelectRegionVersion() -> i32;
            inst fn get_favoritesLevelIds() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_gameplayModifiers() -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            inst fn get_guestPlayerNames() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_lastSelectedBeatmapCharacteristic() -> __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>;
            inst fn get_lastSelectedBeatmapDifficulty() -> crate::GlobalNamespace::BeatmapDifficulty;
            inst fn get_levelsStatsData() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::BeatmapKey, __il::Gc<crate::GlobalNamespace::PlayerLevelStatsData>>>;
            inst fn get_missionsStatsData() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerMissionStatsData>>>;
            inst fn get_multiplayerModeSettings() -> __il::Gc<crate::GlobalNamespace::MultiplayerModeSettings>;
            inst fn get_overrideEnvironmentSettings() -> __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>;
            inst fn get_playerAgreements() -> __il::Gc<crate::GlobalNamespace::PlayerAgreements>;
            inst fn get_playerAllOverallStatsData() -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData>;
            inst fn get_playerId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_playerName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_playerSpecificSettings() -> __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>;
            inst fn get_practiceSettings() -> __il::Gc<crate::GlobalNamespace::PracticeSettings>;
            inst fn get_promoCounters() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>;
            inst fn get_selectedAvatarSystemTypeId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_shouldShow360Warning() -> bool;
            inst fn get_shouldShowTutorialPrompt() -> bool;
            inst fn get_showedMissionHelpIds() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_userAgeCategory() -> crate::OculusStudios::Platform::Core::UserAgeCategory;
            inst fn remove_didIncreaseNumberOfGameplaysEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_favoriteLevelsSetDidChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_gameplayModifiersDidChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_agreedToEula(value: bool);
            inst fn set_agreedToMultiplayerDisclaimer(value: bool);
            inst fn set_colorSchemesSettings(value: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>);
            inst fn set_currentDlcPromoDisplayCount(value: i32);
            inst fn set_currentDlcPromoId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_desiredSensitivityFlag(value: crate::GlobalNamespace::PlayerSensitivityFlag);
            inst fn set_didSelectLanguage(value: bool);
            inst fn set_didSelectRegionVersion(value: i32);
            inst fn set_favoritesLevelIds(value: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>);
            inst fn set_gameplayModifiers(value: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn set_guestPlayerNames(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn set_lastSelectedBeatmapCharacteristic(value: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>);
            inst fn set_lastSelectedBeatmapDifficulty(value: crate::GlobalNamespace::BeatmapDifficulty);
            inst fn set_levelsStatsData(value: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::BeatmapKey, __il::Gc<crate::GlobalNamespace::PlayerLevelStatsData>>>);
            inst fn set_missionsStatsData(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerMissionStatsData>>>);
            inst fn set_multiplayerModeSettings(value: __il::Gc<crate::GlobalNamespace::MultiplayerModeSettings>);
            inst fn set_overrideEnvironmentSettings(value: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>);
            inst fn set_playerAgreements(value: __il::Gc<crate::GlobalNamespace::PlayerAgreements>);
            inst fn set_playerAllOverallStatsData(value: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData>);
            inst fn set_playerId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_playerName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_playerSpecificSettings(value: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>);
            inst fn set_practiceSettings(value: __il::Gc<crate::GlobalNamespace::PracticeSettings>);
            inst fn set_promoCounters(value: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>);
            inst fn set_selectedAvatarSystemTypeId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_shouldShow360Warning(value: bool);
            inst fn set_shouldShowTutorialPrompt(value: bool);
            inst fn set_showedMissionHelpIds(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn set_userAgeCategory(value: crate::OculusStudios::Platform::Core::UserAgeCategory);
        }
    }
}
