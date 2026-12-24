use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HealthWarningFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "HealthWarningFlowCoordinator", feature = "HealthWarningFlowCoordinator")]
    class HealthWarningFlowCoordinator: crate::HMUI::FlowCoordinator, marker = UnityObject {
        fields {
            pub _selectLanguageViewController: __il::Gc<crate::GlobalNamespace::SelectLanguageViewController>,
            pub _selectRegionViewController: __il::Gc<crate::GlobalNamespace::SelectRegionViewController>,
            pub _eulaViewController: __il::Gc<crate::GlobalNamespace::EulaViewController>,
            pub _privacyPolicyViewController: __il::Gc<crate::GlobalNamespace::PrivacyPolicyViewController>,
            pub _healthWarningViewController: __il::Gc<crate::GlobalNamespace::HealthWarningViewController>,
            pub _explicitContentWarningViewController: __il::Gc<crate::GlobalNamespace::ExplicitContentWarningViewController>,
            pub _noUserAgeWarningViewController: __il::Gc<crate::GlobalNamespace::NoUserAgeWarningViewController>,
            pub _endOfLifeNoticeViewController: __il::Gc<crate::GlobalNamespace::EndOfLifeNoticeViewController>,
            pub _fadeInOutController: __il::Gc<crate::GlobalNamespace::FadeInOutController>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _healthWarningSceneSetupData: __il::Gc<crate::GlobalNamespace::HealthWarningSceneSetupData>,
            pub _fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
            pub _viewControllerTitles: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::HMUI::ViewController>, __il::Gc<__il::Il2CppString>>>,
            pub _selectedRegion: crate::GlobalNamespace::Region,
            pub _openedWithLanguage: crate::BGLib::Polyglot::LocalizationLanguage,
            pub _updateUacTask: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub _filterDiscontinuedSongsTask: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        consts {
            kEulaTitleLocalizationKey: &'static str = "EULA_TITLE";
            kExplicitContentTitleLocalizationKey: &'static str = "EXPLICIT_CONTENT_TITLE";
            kHealthAndSafetyWarningTitleLocalizationKey: &'static str = "HEALTH_AND_SAFETY_WARNING_TITLE";
            kPrivacyPolicyTitleLocalizationKey: &'static str = "PRIVACY_POLICY_TITLE";
            kSelectLanguageLocalizationKey: &'static str = "SELECT_LANGUAGE";
            kSelectRegionLocalizationKey: &'static str = "SELECT_REGION";
        }
        methods {
            inst fn AgreeToEulaAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn AgreeToPrivacyPolicyAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn RunAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn SelectLanguageAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn SelectRegionAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ShowExplicitContentWarningAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ShowHealthWarningAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ShowSelectLanguageViewControllerAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ShowTopViewController(viewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn ShowTopViewControllerAsync_CompletableViewController0(viewController: __il::Gc<crate::GlobalNamespace::CompletableViewController>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "ShowTopViewControllerAsync";
            inst fn ShowTopViewControllerAsync_CompletableViewController_1_1<T>(viewController: __il::Gc<crate::GlobalNamespace::CompletableViewController_1<T>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>> = "ShowTopViewControllerAsync";
            virtual(8) fn TopViewControllerWillChange(oldViewController: __il::Gc<crate::HMUI::ViewController>, newViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn UpdateUacAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _RunAsync_b__31_0() -> bool = "<RunAsync>b__31_0";
            inst fn _ShowSelectLanguageViewControllerAsync_g__HandleDidChangeLanguage_33_0(language: crate::BGLib::Polyglot::LocalizationLanguage) = "<ShowSelectLanguageViewControllerAsync>g__HandleDidChangeLanguage|33_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
