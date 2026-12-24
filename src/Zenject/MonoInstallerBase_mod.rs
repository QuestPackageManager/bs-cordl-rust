use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MonoInstallerBase")]
cordl_type! {
    #[il2cpp("Zenject", "MonoInstallerBase", feature = "Zenject+MonoInstallerBase")]
    class MonoInstallerBase: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::Zenject::IInstaller,
        }
        fields {
            pub _Container_k__BackingField: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            virtual(7) fn Start();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenPropertySetter0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            virtual(6) fn get_IsEnabled() -> bool;
            inst fn set_Container(value: __il::Gc<crate::Zenject::DiContainer>);
        }
    }
}
