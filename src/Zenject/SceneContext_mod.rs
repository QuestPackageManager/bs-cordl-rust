use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SceneContext")]
cordl_type! {
    #[il2cpp("Zenject", "SceneContext", feature = "Zenject+SceneContext")]
    class SceneContext: crate::Zenject::RunnableContext, marker = UnityObject {
        fields {
            pub PreInstall: __il::Gc<crate::System::Action>,
            pub PostInstall: __il::Gc<crate::System::Action>,
            pub PreResolve: __il::Gc<crate::System::Action>,
            pub PostResolve: __il::Gc<crate::System::Action>,
            pub OnPreInstall: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
            pub OnPostInstall: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
            pub OnPreResolve: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
            pub OnPostResolve: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
            pub _parentNewObjectsUnderSceneContext: bool,
            pub _contractNames: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _parentContractNames: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _decoratorContexts: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::SceneDecoratorContext>>>,
            pub _hasInstalled: bool,
            pub _hasResolved: bool,
        }
        methods {
            inst fn Awake();
            static fn Create() -> __il::Gc<crate::Zenject::SceneContext>;
            virtual(7) fn GetInjectableMonoBehaviours(monoBehaviours: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            inst fn GetParentContainers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::DiContainer>>>;
            virtual(5) fn GetRootGameObjects() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::GameObject>>>;
            inst fn Install();
            inst fn InstallBindings(injectableMonoBehaviours: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            inst fn LookupDecoratorContexts() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::SceneDecoratorContext>>>;
            ctor fn New();
            static fn NoDomainReloadInit();
            inst fn Resolve();
            virtual(9) fn RunInternal();
            inst fn Validate();
            inst fn _LookupDecoratorContexts_b__51_2(decoratorContext: __il::Gc<crate::Zenject::SceneDecoratorContext>) -> bool = "<LookupDecoratorContexts>b__51_2";
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
            inst fn add_PostInstall(value: __il::Gc<crate::System::Action>);
            inst fn add_PostResolve(value: __il::Gc<crate::System::Action>);
            inst fn add_PreInstall(value: __il::Gc<crate::System::Action>);
            inst fn add_PreResolve(value: __il::Gc<crate::System::Action>);
            virtual(4) fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn get_ContractNames() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_HasInstalled() -> bool;
            inst fn get_HasResolved() -> bool;
            inst fn get_IsValidating() -> bool;
            inst fn get_ParentContractNames() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_ParentNewObjectsUnderSceneContext() -> bool;
            inst fn remove_PostInstall(value: __il::Gc<crate::System::Action>);
            inst fn remove_PostResolve(value: __il::Gc<crate::System::Action>);
            inst fn remove_PreInstall(value: __il::Gc<crate::System::Action>);
            inst fn remove_PreResolve(value: __il::Gc<crate::System::Action>);
            inst fn set_ContractNames(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>);
            inst fn set_ParentContractNames(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>);
            inst fn set_ParentNewObjectsUnderSceneContext(value: bool);
        }
    }
}
