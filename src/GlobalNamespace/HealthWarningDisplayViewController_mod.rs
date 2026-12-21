use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HealthWarningDisplayViewController")]
cordl_type! {
    #[il2cpp("", "HealthWarningDisplayViewController", feature = "HealthWarningDisplayViewController")]
    class HealthWarningDisplayViewController: crate::HMUI::ViewController {
        fields {
            pub _healthAndSafetyTextMesh: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _healthAndSafetyFullLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _showShortHealthAndSafety: bool,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
