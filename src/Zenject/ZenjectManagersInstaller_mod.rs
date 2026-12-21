use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ZenjectManagersInstaller")]
cordl_type! {
    #[il2cpp("Zenject", "ZenjectManagersInstaller", feature = "Zenject+ZenjectManagersInstaller")]
    class ZenjectManagersInstaller: crate::Zenject::Installer_1<__il::Gc<crate::Zenject::ZenjectManagersInstaller>> {
        methods {
            virtual(7) fn InstallBindings();
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
