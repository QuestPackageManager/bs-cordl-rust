use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ScriptableObjectInstallerBase")]
cordl_type! {
    #[il2cpp("Zenject", "ScriptableObjectInstallerBase", feature = "Zenject+ScriptableObjectInstallerBase")]
    class ScriptableObjectInstallerBase: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::Zenject::IInstaller,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            virtual(6) fn InstallBindings();
            ctor fn New();
            inst fn Zenject_IInstaller_get_IsEnabled() -> bool = "Zenject.IInstaller.get_IsEnabled";
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenFieldSetter0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
        }
    }
}
