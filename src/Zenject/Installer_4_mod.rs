use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Installer_4")]
cordl_type! {
    #[il2cpp("Zenject", "Installer`4", feature = "Zenject+Installer_4")]
    class Installer_4<TParam1, TParam2, TParam3, TDerived>: crate::Zenject::InstallerBase, contract = Installer_4_Methods {
        methods {
            static fn Install(container: __il::Gc<crate::Zenject::DiContainer>, p1: TParam1, p2: TParam2, p3: TParam3);
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
