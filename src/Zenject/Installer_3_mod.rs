use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Installer_3")]
cordl_type! {
    #[il2cpp("Zenject", "Installer`3", feature = "Zenject+Installer_3")]
    class Installer_3<TParam1, TParam2, TDerived>: crate::Zenject::InstallerBase, contract = Installer_3_Methods {
        methods {
            static fn Install(container: __il::Gc<crate::Zenject::DiContainer>, p1: TParam1, p2: TParam2);
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
