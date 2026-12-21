use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+DefaultGameObjectParentInstaller")]
cordl_type! {
    #[il2cpp("Zenject", "DefaultGameObjectParentInstaller", feature = "Zenject+DefaultGameObjectParentInstaller")]
    class DefaultGameObjectParentInstaller: crate::Zenject::Installer_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Zenject::DefaultGameObjectParentInstaller>> {
        fields {
            pub _name: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "Zenject+DefaultGameObjectParentInstaller+DefaultParentObjectDestroyer")]
            pub DefaultParentObjectDestroyer = crate::Zenject::DefaultGameObjectParentInstaller_DefaultParentObjectDestroyer;
        }
        methods {
            virtual(7) fn InstallBindings();
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Zenject+DefaultGameObjectParentInstaller+DefaultParentObjectDestroyer"
)]
cordl_type! {
    #[il2cpp("Zenject", "DefaultGameObjectParentInstaller/DefaultParentObjectDestroyer", feature = "Zenject+DefaultGameObjectParentInstaller+DefaultParentObjectDestroyer")]
    class DefaultGameObjectParentInstaller_DefaultParentObjectDestroyer: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _gameObject: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            inst fn Dispose();
            ctor fn New(gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(gameObject: __il::Gc<crate::UnityEngine::GameObject>) = ".ctor";
        }
    }
}
