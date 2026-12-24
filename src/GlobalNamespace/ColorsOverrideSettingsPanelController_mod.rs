use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorsOverrideSettingsPanelController")]
cordl_type! {
    #[il2cpp("", "ColorsOverrideSettingsPanelController", feature = "ColorsOverrideSettingsPanelController")]
    class ColorsOverrideSettingsPanelController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IRefreshable,
        }
        fields {
            pub _overrideColorsToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _detailsPanelGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _colorSchemeDropDown: __il::Gc<crate::GlobalNamespace::ColorSchemeDropdown>,
            pub _editColorSchemeController: __il::Gc<crate::GlobalNamespace::EditColorSchemeController>,
            pub _editColorSchemeModalView: __il::Gc<crate::HMUI::ModalView>,
            pub _editColorSchemeButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _colorOverrideTypeDropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub _presentPanelAnimation: __il::Gc<crate::HMUI::PanelAnimationSO>,
            pub _dismissPanelAnimation: __il::Gc<crate::HMUI::PanelAnimationSO>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub _settingsChangeAnalytics: __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsChangeAnalytics>,
            pub _colorSchemesSettings: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>,
            pub _initialized: bool,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _isDirty: bool,
        }
        consts {
            kColorTypeOverrideAllLocalizationKey: &'static str = "COLOR_TYPE_OVERRIDE_ALL";
            kColorTypeOverrideNotesOnlyLocalizationKey: &'static str = "COLOR_TYPE_OVERRIDE_NOTES_ONLY";
        }
        methods {
            inst fn HandleColorOverrideTypeDropdownDidSelectCellWithIdx(_cordl__: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            inst fn HandleDropDownDidSelectCellWithIdx(dropDownWithTableView: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            inst fn HandleEditColorSchemeButtonWasPressed();
            inst fn HandleEditColorSchemeControllerDidChangeColorScheme(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>);
            inst fn HandleEditColorSchemeControllerDidFinish();
            inst fn HandleOverrideColorsToggleValueChanged(isOn: bool);
            inst fn HideDropdown(animated: bool);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Refresh();
            inst fn SetData(colorSchemesSettings: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>);
            inst fn _HandleOverrideColorsToggleValueChanged_b__26_0() = "<HandleOverrideColorsToggleValueChanged>b__26_0";
            inst fn _ctor() = ".ctor";
            inst fn get_editColorSchemeModalView() -> __il::Gc<crate::HMUI::ModalView>;
        }
    }
}
