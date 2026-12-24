use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorDynamicContext")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorDynamicContext", feature = "Zenject+SubContainerCreatorDynamicContext")]
    class SubContainerCreatorDynamicContext: __il::Il2CppObject, contract = SubContainerCreatorDynamicContext_Methods {
        implements {
            crate::Zenject::ISubContainerCreator,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            abstract(5) fn AddInstallers(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::GameObjectContext>);
            abstract(6) fn CreateGameObject(shouldMakeActive: __il::ByRefMut<bool>) -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, parentContext: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>) = ".ctor";
            inst fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
        }
    }
}
