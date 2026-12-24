use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MonoInstaller_6")]
cordl_type! {
    #[il2cpp("Zenject", "MonoInstaller`6", feature = "Zenject+MonoInstaller_6")]
    class MonoInstaller_6<TParam1, TParam2, TParam3, TParam4, TParam5, TDerived>: crate::Zenject::MonoInstallerBase, marker = UnityObject {
        methods {
            static fn InstallFromResource_DiContainer_TParam1_TParam2_TParam3_TParam4_TParam5_0(container: __il::Gc<crate::Zenject::DiContainer>, p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5) -> TDerived = "InstallFromResource";
            static fn InstallFromResource_Il2CppString_DiContainer_TParam1_TParam2_TParam3_TParam4_TParam5_1(resourcePath: __il::Gc<__il::Il2CppString>, container: __il::Gc<crate::Zenject::DiContainer>, p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5) -> TDerived = "InstallFromResource";
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
