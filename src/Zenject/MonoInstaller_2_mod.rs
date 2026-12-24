use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MonoInstaller_2")]
cordl_type! {
    #[il2cpp("Zenject", "MonoInstaller`2", feature = "Zenject+MonoInstaller_2")]
    class MonoInstaller_2<TParam1, TDerived>: crate::Zenject::MonoInstallerBase, marker = UnityObject {
        methods {
            static fn InstallFromResource_DiContainer_TParam1_0(container: __il::Gc<crate::Zenject::DiContainer>, p1: TParam1) -> TDerived = "InstallFromResource";
            static fn InstallFromResource_Il2CppString_DiContainer_TParam1_1(resourcePath: __il::Gc<__il::Il2CppString>, container: __il::Gc<crate::Zenject::DiContainer>, p1: TParam1) -> TDerived = "InstallFromResource";
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
