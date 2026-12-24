use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SpawnChevronObjectPoolsInstaller")]
cordl_type! {
    #[il2cpp("", "SpawnChevronObjectPoolsInstaller", feature = "SpawnChevronObjectPoolsInstaller")]
    class SpawnChevronObjectPoolsInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _spawnRotationChevronPrefab: __il::Gc<crate::GlobalNamespace::SpawnRotationChevron>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
