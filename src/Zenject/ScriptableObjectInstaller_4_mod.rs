use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ScriptableObjectInstaller_4")]
cordl_type! {
    #[il2cpp("Zenject", "ScriptableObjectInstaller`4", feature = "Zenject+ScriptableObjectInstaller_4")]
    class ScriptableObjectInstaller_4<TParam1, TParam2, TParam3, TDerived>: crate::Zenject::ScriptableObjectInstallerBase, marker = UnityObject {
        methods {
            static fn InstallFromResource_DiContainer_TParam1_TParam2_TParam3_0(container: __il::Gc<crate::Zenject::DiContainer>, p1: TParam1, p2: TParam2, p3: TParam3) -> TDerived = "InstallFromResource";
            static fn InstallFromResource_Il2CppString_DiContainer_TParam1_TParam2_TParam3_1(resourcePath: __il::Gc<__il::Il2CppString>, container: __il::Gc<crate::Zenject::DiContainer>, p1: TParam1, p2: TParam2, p3: TParam3) -> TDerived = "InstallFromResource";
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
