use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MonoInstaller_1")]
cordl_type! {
    #[il2cpp("Zenject", "MonoInstaller`1", feature = "Zenject+MonoInstaller_1")]
    class MonoInstaller_1<TDerived>: crate::Zenject::MonoInstaller, marker = UnityObject {
        methods {
            static fn InstallFromResource_DiContainer0(container: __il::Gc<crate::Zenject::DiContainer>) -> TDerived = "InstallFromResource";
            static fn InstallFromResource_DiContainer_Il2CppArray2(container: __il::Gc<crate::Zenject::DiContainer>, extraArgs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> TDerived = "InstallFromResource";
            static fn InstallFromResource_Il2CppString_DiContainer1(resourcePath: __il::Gc<__il::Il2CppString>, container: __il::Gc<crate::Zenject::DiContainer>) -> TDerived = "InstallFromResource";
            static fn InstallFromResource_Il2CppString_DiContainer_Il2CppArray3(resourcePath: __il::Gc<__il::Il2CppString>, container: __il::Gc<crate::Zenject::DiContainer>, extraArgs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> TDerived = "InstallFromResource";
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
