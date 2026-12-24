use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplaySetupViewController")]
cordl_type! {
    #[il2cpp("", "GameplaySetupViewController", feature = "GameplaySetupViewController")]
    class GameplaySetupViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _selectionSegmentedControl: __il::Gc<crate::HMUI::TextSegmentedControl>,
            pub _playerSettingsPanelController: __il::Gc<crate::GlobalNamespace::PlayerSettingsPanelController>,
            pub _gameplayModifiersPanelController: __il::Gc<crate::GlobalNamespace::GameplayModifiersPanelController>,
            pub _environmentOverrideSettingsPanelController: __il::Gc<crate::GlobalNamespace::EnvironmentOverrideSettingsPanelController>,
            pub _colorsOverrideSettingsPanelController: __il::Gc<crate::GlobalNamespace::ColorsOverrideSettingsPanelController>,
            pub _multiplayerSettingsPanelController: __il::Gc<crate::GlobalNamespace::MultiplayerSettingsPanelController>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _settingsChangeAnalytics: __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsChangeAnalytics>,
            pub _panels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::GameplaySetupViewController_Panel>>>,
            pub _activePanelIdx: i32,
            pub _showModifiers: bool,
            pub _showEnvironmentOverrideSettings: bool,
            pub _showColorSchemesSettings: bool,
            pub _showMultiplayer: bool,
            pub _shouldRefreshContent: bool,
        }
        consts {
            kButtonColorsLocalizationKey: &'static str = "BUTTON_COLORS";
            kButtonEnvironmentsLocalizationKey: &'static str = "BUTTON_ENVIRONMENTS";
            kButtonModifiersLocalizationKey: &'static str = "BUTTON_MODIFIERS";
        }
        types {
            #[cfg(feature = "GameplaySetupViewController+Panel")]
            pub Panel = crate::GlobalNamespace::GameplaySetupViewController_Panel;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleGameplayModifiersPanelControllerDidChangeGameplayModifiers();
            inst fn HandlePlayerSettingsPanelControllerDidChangePlayerSettings();
            inst fn HandleSelectionSegmentedControlDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellIdx: i32);
            inst fn Init();
            ctor fn New();
            inst fn OnDisable();
            inst fn RefreshActivePanel();
            inst fn RefreshContent();
            inst fn SetActivePanel(panelIdx: i32);
            inst fn SetIsInteractable(interactable: bool);
            inst fn Setup(showModifiers: bool, showEnvironmentOverrideSettings: bool, showColorSchemesSettings: bool, showMultiplayer: bool, playerSettingsPanelLayout: crate::GlobalNamespace::PlayerSettingsPanelController_PlayerSettingsPanelLayout);
            inst fn _ctor() = ".ctor";
            inst fn get_colorSchemesSettings() -> __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>;
            inst fn get_environmentOverrideSettings() -> __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>;
            inst fn get_gameplayModifiers() -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            inst fn get_playerSettings() -> __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>;
        }
    }
}
#[cfg(feature = "cordl_class_GameplaySetupViewController+Panel")]
cordl_type! {
    #[il2cpp("", "GameplaySetupViewController/Panel", feature = "GameplaySetupViewController+Panel")]
    class GameplaySetupViewController_Panel: __il::Il2CppObject {
        fields {
            pub title: __il::Gc<__il::Il2CppString>,
            pub refreshable: __il::Gc<crate::GlobalNamespace::IRefreshable>,
            pub gameObject: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            ctor fn New(title: __il::Gc<__il::Il2CppString>, refreshable: __il::Gc<crate::GlobalNamespace::IRefreshable>, gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn _ctor(title: __il::Gc<__il::Il2CppString>, refreshable: __il::Gc<crate::GlobalNamespace::IRefreshable>, gameObject: __il::Gc<crate::UnityEngine::GameObject>) = ".ctor";
        }
    }
}
