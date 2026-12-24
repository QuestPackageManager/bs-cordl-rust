use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AppStaticSettingsSO")]
cordl_type! {
    #[il2cpp("", "AppStaticSettingsSO", feature = "AppStaticSettingsSO")]
    class AppStaticSettingsSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub requirePrivacyPolicy: bool,
            pub enable360DegreeLevels: bool,
            pub enableCustomLevels: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
