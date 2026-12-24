use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Installer_5")]
cordl_type! {
    #[il2cpp("Zenject", "Installer`5", feature = "Zenject+Installer_5")]
    class Installer_5<TParam1, TParam2, TParam3, TParam4, TDerived>: crate::Zenject::InstallerBase, contract = Installer_5_Methods {
        methods {
            static fn Install(container: __il::Gc<crate::Zenject::DiContainer>, p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4);
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
