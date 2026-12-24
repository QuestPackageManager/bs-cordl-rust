use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerSettingsPanelController")]
cordl_type! {
    #[il2cpp("", "PlayerSettingsPanelController", feature = "PlayerSettingsPanelController")]
    class PlayerSettingsPanelController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IRefreshable,
        }
        fields {
            pub _leftHandedToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _reduceDebrisToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _noTextsAndHudsToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _advanceHudToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _playerHeightSettingsController: __il::Gc<crate::GlobalNamespace::PlayerHeightSettingsController>,
            pub _playerHeightSettingsCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _automaticPlayerHeightToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _sfxVolumeSettingsController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>,
            pub _saberTrailIntensitySettingsController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>,
            pub _noteJumpDurationTypeSettingsDropdown: __il::Gc<crate::GlobalNamespace::NoteJumpDurationTypeSettingsDropdown>,
            pub _noteJumpFixedDurationSettingsController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>,
            pub _noteJumpFixedDurationSettingsCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _noteJumpStartBeatOffsetDropdown: __il::Gc<crate::GlobalNamespace::NoteJumpStartBeatOffsetDropdown>,
            pub _noteJumpStartBeatOffsetCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _environmentEffectsFilterDefaultPresetDropdown: __il::Gc<crate::GlobalNamespace::EnvironmentEffectsFilterPresetDropdown>,
            pub _environmentEffectsFilterExpertPlusPresetDropdown: __il::Gc<crate::GlobalNamespace::EnvironmentEffectsFilterPresetDropdown>,
            pub _hideNoteSpawnEffectToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _adaptiveSfxToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _autoRestartToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _headsetHapticIntensityController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>,
            pub _arcsVisibilityTypeSettingsDropdown: __il::Gc<crate::GlobalNamespace::ArcVisibilityTypeSettingsDropdown>,
            pub _arcHapticFeedbackCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _arcsHapticFeedbackToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _singleplayerOnlyCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _arcVisibilityWarning: __il::Gc<crate::UnityEngine::GameObject>,
            pub didChangePlayerSettingsEvent: __il::Gc<crate::System::Action>,
            pub _currentArcType: crate::GlobalNamespace::ArcVisibilityType,
            pub _playerData: __il::Gc<crate::GlobalNamespace::PlayerData>,
            pub _playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
            pub _dirty: bool,
            pub _refreshed: bool,
            pub _eventBinder: __il::Gc<crate::GlobalNamespace::EventBinder>,
        }
        consts {
            kDisabledSectionAlpha: f32 = 0.2f32;
        }
        types {
            #[cfg(feature = "PlayerSettingsPanelController+PlayerSettingsPanelLayout")]
            pub PlayerSettingsPanelLayout = crate::GlobalNamespace::PlayerSettingsPanelController_PlayerSettingsPanelLayout;
        }
        methods {
            inst fn Awake();
            inst fn HandleAdvancedHudToggleChanged(on: bool);
            inst fn HandleArcVisibilityDropdownDidSelectCellWithIdx(idx: i32, arcVisibilityType: crate::GlobalNamespace::ArcVisibilityType);
            inst fn HandleHeadsetHapticIntensityControllerValueDidChange(settingsController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, value: f32);
            inst fn HandleLightReductionAmountSelected(obj: i32, environmentEffectsFilterPreset: crate::GlobalNamespace::EnvironmentEffectsFilterPreset);
            inst fn HandleNoTextsAndHudsToggleChanged(on: bool);
            inst fn HandleNoteJumpDurationTypeSettingsDropdownDidSelectCellWithIdx(idx: i32, noteJumpDurationTypeSettings: crate::GlobalNamespace::NoteJumpDurationTypeSettings);
            inst fn HandleNoteJumpFixedDurationSettingsControllerValueDidChange(formattedFloatListSettingsController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, value: f32);
            inst fn HandleNoteJumpStartBeatOffsetPositionSelected(idx: i32, startBeatOffset: f32);
            inst fn HandlePlayerHeightSettingsControllerValueDidChange(value: f32);
            inst fn HandleSFXVolumeSettingsControllerValueDidChange(settingsController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, value: f32);
            inst fn HandleSaberTrailIntensitySettingsControllerValueDidChange(settingsController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, value: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Refresh();
            inst fn RefreshArcsWarning(arcVisibilityType: crate::GlobalNamespace::ArcVisibilityType, forceRebuild: bool);
            inst fn RefreshNoteJumpUI(noteJumpDurationTypeSettings: crate::GlobalNamespace::NoteJumpDurationTypeSettings);
            inst fn SetData(playerData: __il::Gc<crate::GlobalNamespace::PlayerData>);
            inst fn SetIsDirty();
            inst fn SetLayout(layout: crate::GlobalNamespace::PlayerSettingsPanelController_PlayerSettingsPanelLayout);
            inst fn SetSectionDisabled(sectionCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>, disable: bool);
            inst fn UnsubscribeAllUICallbacks();
            inst fn _OnEnable_b__42_0(on: bool) = "<OnEnable>b__42_0";
            inst fn _OnEnable_b__42_1(on: bool) = "<OnEnable>b__42_1";
            inst fn _OnEnable_b__42_2(on: bool) = "<OnEnable>b__42_2";
            inst fn _OnEnable_b__42_3(on: bool) = "<OnEnable>b__42_3";
            inst fn _OnEnable_b__42_4(on: bool) = "<OnEnable>b__42_4";
            inst fn _OnEnable_b__42_5(on: bool) = "<OnEnable>b__42_5";
            inst fn _OnEnable_b__42_6(on: bool) = "<OnEnable>b__42_6";
            inst fn _OnEnable_b__42_7() = "<OnEnable>b__42_7";
            inst fn _OnEnable_b__42_8() = "<OnEnable>b__42_8";
            inst fn _ctor() = ".ctor";
            inst fn add_didChangePlayerSettingsEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_playerSpecificSettings() -> __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>;
            inst fn remove_didChangePlayerSettingsEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_PlayerSettingsPanelController+PlayerSettingsPanelLayout")]
cordl_type! {
    #[il2cpp("", "PlayerSettingsPanelController/PlayerSettingsPanelLayout")]
    enum PlayerSettingsPanelController_PlayerSettingsPanelLayout: i32 {
        All = 0i32,
        Multiplayer = 2i32,
        Singleplayer = 1i32,
    }
}
