use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+InitializationInstaller")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "InitializationInstaller", feature = "BeatSaber+Destinations+InitializationInstaller")]
    class InitializationInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
