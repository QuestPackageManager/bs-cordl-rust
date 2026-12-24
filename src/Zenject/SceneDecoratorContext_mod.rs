use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SceneDecoratorContext")]
cordl_type! {
    #[il2cpp("Zenject", "SceneDecoratorContext", feature = "Zenject+SceneDecoratorContext")]
    class SceneDecoratorContext: crate::Zenject::Context, marker = UnityObject {
        fields {
            pub _lateInstallers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::MonoInstaller>>>,
            pub _lateInstallerPrefabs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::MonoInstaller>>>,
            pub _lateScriptableObjectInstallers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::ScriptableObjectInstaller>>>,
            pub _decoratedContractName: __il::Gc<__il::Il2CppString>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _injectableMonoBehaviours: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>,
        }
        methods {
            virtual(7) fn GetInjectableMonoBehaviours(monoBehaviours: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            virtual(5) fn GetRootGameObjects() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::GameObject>>>;
            inst fn Initialize(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn InstallDecoratorInstallers();
            inst fn InstallDecoratorSceneBindings();
            inst fn InstallLateDecoratorInstallers();
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn get_DecoratedContractName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_LateInstallerPrefabs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::MonoInstaller>>>;
            inst fn get_LateInstallers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::MonoInstaller>>>;
            inst fn get_LateScriptableObjectInstallers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::ScriptableObjectInstaller>>>;
            inst fn set_LateInstallerPrefabs(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::MonoInstaller>>>);
            inst fn set_LateInstallers(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::MonoInstaller>>>);
            inst fn set_LateScriptableObjectInstallers(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::ScriptableObjectInstaller>>>);
        }
    }
}
