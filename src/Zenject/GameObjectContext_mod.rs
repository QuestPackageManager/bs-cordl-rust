use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+GameObjectContext")]
cordl_type! {
    #[il2cpp("Zenject", "GameObjectContext", feature = "Zenject+GameObjectContext")]
    class GameObjectContext: crate::Zenject::RunnableContext, marker = UnityObject {
        fields {
            pub PreInstall: __il::Gc<crate::System::Action>,
            pub PostInstall: __il::Gc<crate::System::Action>,
            pub PreResolve: __il::Gc<crate::System::Action>,
            pub PostResolve: __il::Gc<crate::System::Action>,
            pub _kernel: __il::Gc<crate::Zenject::MonoKernel>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            inst fn Construct(parentContainer: __il::Gc<crate::Zenject::DiContainer>);
            virtual(7) fn GetInjectableMonoBehaviours(monoBehaviours: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            virtual(5) fn GetRootGameObjects() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::GameObject>>>;
            inst fn InstallBindings(injectableMonoBehaviours: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            ctor fn New();
            virtual(9) fn RunInternal();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenInjectMethod0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
            inst fn add_PostInstall(value: __il::Gc<crate::System::Action>);
            inst fn add_PostResolve(value: __il::Gc<crate::System::Action>);
            inst fn add_PreInstall(value: __il::Gc<crate::System::Action>);
            inst fn add_PreResolve(value: __il::Gc<crate::System::Action>);
            virtual(4) fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn remove_PostInstall(value: __il::Gc<crate::System::Action>);
            inst fn remove_PostResolve(value: __il::Gc<crate::System::Action>);
            inst fn remove_PreInstall(value: __il::Gc<crate::System::Action>);
            inst fn remove_PreResolve(value: __il::Gc<crate::System::Action>);
        }
    }
}
