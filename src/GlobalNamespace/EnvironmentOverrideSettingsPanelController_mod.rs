use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentOverrideSettingsPanelController")]
cordl_type! {
    #[il2cpp("", "EnvironmentOverrideSettingsPanelController", feature = "EnvironmentOverrideSettingsPanelController")]
    class EnvironmentOverrideSettingsPanelController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IRefreshable,
        }
        fields {
            pub _overrideEnvironmentsToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _elementsGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::EnvironmentOverrideSettingsPanelController_Elements>>>,
            pub _presentPanelAnimation: __il::Gc<crate::HMUI::PanelAnimationSO>,
            pub _dismissPanelAnimation: __il::Gc<crate::HMUI::PanelAnimationSO>,
            pub _environmentListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub _settingsChangeAnalytics: __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsChangeAnalytics>,
            pub _overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>,
            pub _initialized: bool,
        }
        types {
            #[cfg(feature = "EnvironmentOverrideSettingsPanelController+Elements")]
            pub Elements = crate::GlobalNamespace::EnvironmentOverrideSettingsPanelController_Elements;
        }
        methods {
            inst fn HandleDropDownDidSelectCellWithIdx(dropDownWithTableView: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            inst fn HandleOverrideEnvironmentsToggleValueChanged(isOn: bool);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn Refresh();
            inst fn SetData(overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>);
            inst fn _HandleOverrideEnvironmentsToggleValueChanged_b__16_0() = "<HandleOverrideEnvironmentsToggleValueChanged>b__16_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_EnvironmentOverrideSettingsPanelController+Elements")]
cordl_type! {
    #[il2cpp("", "EnvironmentOverrideSettingsPanelController/Elements", feature = "EnvironmentOverrideSettingsPanelController+Elements")]
    class EnvironmentOverrideSettingsPanelController_Elements: __il::Il2CppObject {
        fields {
            pub label: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub simpleTextDropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub environmentType: crate::GlobalNamespace::EnvironmentType,
            pub localizationKey: __il::Gc<__il::Il2CppString>,
            pub _environmentInfos_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_environmentInfos() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>;
            inst fn set_environmentInfos(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>);
        }
    }
}
