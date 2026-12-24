use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ProjectContext")]
cordl_type! {
    #[il2cpp("Zenject", "ProjectContext", feature = "Zenject+ProjectContext")]
    class ProjectContext: crate::Zenject::Context, marker = UnityObject {
        fields {
            pub PreInstall: __il::Gc<crate::System::Action>,
            pub PostInstall: __il::Gc<crate::System::Action>,
            pub PreResolve: __il::Gc<crate::System::Action>,
            pub PostResolve: __il::Gc<crate::System::Action>,
            pub _parentNewObjectsUnderContext: bool,
            pub _editorReflectionBakingCoverageMode: crate::Zenject::ReflectionBakingCoverageModes,
            pub _buildsReflectionBakingCoverageMode: crate::Zenject::ReflectionBakingCoverageModes,
            pub _settings: __il::Gc<crate::Zenject::ZenjectSettings>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
        }
        consts {
            ProjectContextResourcePath: &'static str = "ProjectContext";
            ProjectContextResourcePathOld: &'static str = "ProjectCompositionRoot";
        }
        methods {
            inst fn Awake();
            inst fn EnsureIsInitialized();
            virtual(7) fn GetInjectableMonoBehaviours(monoBehaviours: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            virtual(5) fn GetRootGameObjects() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::GameObject>>>;
            inst fn Initialize();
            inst fn InstallBindings(injectableMonoBehaviours: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            static fn InstantiateAndInitialize();
            ctor fn New();
            static fn NoDomainReloadInit();
            static fn TryGetPrefab() -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
            inst fn add_PostInstall(value: __il::Gc<crate::System::Action>);
            inst fn add_PostResolve(value: __il::Gc<crate::System::Action>);
            inst fn add_PreInstall(value: __il::Gc<crate::System::Action>);
            inst fn add_PreResolve(value: __il::Gc<crate::System::Action>);
            virtual(4) fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            static fn get_HasInstance() -> bool;
            static fn get_Instance() -> __il::Gc<crate::Zenject::ProjectContext>;
            inst fn get_ParentNewObjectsUnderContext() -> bool;
            static fn get_ValidateOnNextRun() -> bool;
            inst fn remove_PostInstall(value: __il::Gc<crate::System::Action>);
            inst fn remove_PostResolve(value: __il::Gc<crate::System::Action>);
            inst fn remove_PreInstall(value: __il::Gc<crate::System::Action>);
            inst fn remove_PreResolve(value: __il::Gc<crate::System::Action>);
            inst fn set_ParentNewObjectsUnderContext(value: bool);
            static fn set_ValidateOnNextRun(value: bool);
        }
    }
}
