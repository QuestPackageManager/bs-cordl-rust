use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ScriptableObjectInstaller")]
cordl_type! {
    #[il2cpp("Zenject", "ScriptableObjectInstaller", feature = "Zenject+ScriptableObjectInstaller")]
    class ScriptableObjectInstaller: crate::Zenject::ScriptableObjectInstallerBase, marker = UnityObject {
        methods {
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
