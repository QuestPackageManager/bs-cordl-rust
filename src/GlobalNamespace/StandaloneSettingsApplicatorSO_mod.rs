use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandaloneSettingsApplicatorSO")]
cordl_type! {
    #[il2cpp("", "StandaloneSettingsApplicatorSO", feature = "StandaloneSettingsApplicatorSO")]
    class StandaloneSettingsApplicatorSO: crate::GlobalNamespace::SettingsApplicatorSO, marker = UnityObject {
        methods {
            virtual(6) fn ApplyWindowSettings(settings: __il::ByRef<crate::BeatSaber::Settings::WindowSettings>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
