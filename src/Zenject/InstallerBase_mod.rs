use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InstallerBase")]
cordl_type! {
    #[il2cpp("Zenject", "InstallerBase", feature = "Zenject+InstallerBase")]
    class InstallerBase: __il::Il2CppObject, contract = InstallerBase_Methods {
        implements {
            crate::Zenject::IInstaller,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            abstract(7) fn InstallBindings();
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenFieldSetter0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            virtual(6) fn get_IsEnabled() -> bool;
        }
    }
}
