use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ScriptableObjectInstaller_1")]
cordl_type! {
    #[il2cpp("Zenject", "ScriptableObjectInstaller`1", feature = "Zenject+ScriptableObjectInstaller_1")]
    class ScriptableObjectInstaller_1<TDerived>: crate::Zenject::ScriptableObjectInstaller, marker = UnityObject {
        methods {
            static fn InstallFromResource_DiContainer0(container: __il::Gc<crate::Zenject::DiContainer>) -> TDerived = "InstallFromResource";
            static fn InstallFromResource_Il2CppString_DiContainer1(resourcePath: __il::Gc<__il::Il2CppString>, container: __il::Gc<crate::Zenject::DiContainer>) -> TDerived = "InstallFromResource";
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
