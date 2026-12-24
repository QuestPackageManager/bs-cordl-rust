use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Installer_1")]
cordl_type! {
    #[il2cpp("Zenject", "Installer`1", feature = "Zenject+Installer_1")]
    class Installer_1<TDerived>: crate::Zenject::InstallerBase, contract = Installer_1_Methods {
        methods {
            static fn Install(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
