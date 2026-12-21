use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GameSettings+ControllerProfileInstaller")]
cordl_type! {
    #[il2cpp("BeatSaber.GameSettings", "ControllerProfileInstaller", feature = "BeatSaber+GameSettings+ControllerProfileInstaller")]
    class ControllerProfileInstaller: crate::Zenject::Installer_1<__il::Gc<crate::BeatSaber::GameSettings::ControllerProfileInstaller>> {
        methods {
            virtual(7) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
