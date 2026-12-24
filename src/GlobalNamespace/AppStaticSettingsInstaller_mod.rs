use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AppStaticSettingsInstaller")]
cordl_type! {
    #[il2cpp("", "AppStaticSettingsInstaller", feature = "AppStaticSettingsInstaller")]
    class AppStaticSettingsInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _appStaticSettings: __il::Gc<crate::GlobalNamespace::AppStaticSettingsSO>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
