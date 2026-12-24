use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Installer")]
cordl_type! {
    #[il2cpp("Zenject", "Installer", feature = "Zenject+Installer")]
    class Installer: crate::Zenject::InstallerBase, contract = Installer_Methods {
        methods {
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
