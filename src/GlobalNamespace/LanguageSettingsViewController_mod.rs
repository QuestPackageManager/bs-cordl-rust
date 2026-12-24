use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LanguageSettingsViewController")]
cordl_type! {
    #[il2cpp("", "LanguageSettingsViewController", feature = "LanguageSettingsViewController")]
    class LanguageSettingsViewController: crate::HMUI::ViewController, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
