use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TelemetryModelInstaller")]
cordl_type! {
    #[il2cpp("", "TelemetryModelInstaller", feature = "TelemetryModelInstaller")]
    class TelemetryModelInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
