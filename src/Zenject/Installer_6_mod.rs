use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Installer_6")]
cordl_type! {
    #[il2cpp("Zenject", "Installer`6", feature = "Zenject+Installer_6")]
    class Installer_6<TParam1, TParam2, TParam3, TParam4, TParam5, TDerived>: crate::Zenject::InstallerBase, contract = Installer_6_Methods {
        methods {
            static fn Install(container: __il::Gc<crate::Zenject::DiContainer>, p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5);
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
