use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Installer_2")]
cordl_type! {
    #[il2cpp("Zenject", "Installer`2", feature = "Zenject+Installer_2")]
    class Installer_2<TParam1, TDerived>: crate::Zenject::InstallerBase, contract = Installer_2_Methods {
        methods {
            static fn Install(container: __il::Gc<crate::Zenject::DiContainer>, p1: TParam1);
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
