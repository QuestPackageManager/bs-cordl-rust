use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MonoInstaller")]
cordl_type! {
    #[il2cpp("Zenject", "MonoInstaller", feature = "Zenject+MonoInstaller")]
    class MonoInstaller: crate::Zenject::MonoInstallerBase, marker = UnityObject {
        methods {
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
