use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FireworksItemPoolInstaller")]
cordl_type! {
    #[il2cpp("", "FireworksItemPoolInstaller", feature = "FireworksItemPoolInstaller")]
    class FireworksItemPoolInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _fireworksController: __il::Gc<crate::GlobalNamespace::FireworksController>,
            pub _fireworkItemControllerPrefab: __il::Gc<crate::GlobalNamespace::FireworkItemController>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
