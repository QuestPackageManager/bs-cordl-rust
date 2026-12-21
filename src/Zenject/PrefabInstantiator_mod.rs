use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PrefabInstantiator")]
cordl_type! {
    #[il2cpp("Zenject", "PrefabInstantiator", feature = "Zenject+PrefabInstantiator")]
    class PrefabInstantiator: __il::Il2CppObject {
        implements {
            crate::Zenject::IPrefabInstantiator,
        }
        fields {
            pub _prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _extraArguments: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>,
            pub _gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>,
            pub _argumentTarget: __il::Gc<crate::System::Type>,
            pub _instantiateCallbackTypes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>,
            pub _instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn GetPrefab() -> __il::Gc<crate::UnityEngine::Object>;
            inst fn Instantiate(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>) -> __il::Gc<crate::UnityEngine::GameObject>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, argumentTarget: __il::Gc<crate::System::Type>, instantiateCallbackTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>, extraArguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>, prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>, instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, argumentTarget: __il::Gc<crate::System::Type>, instantiateCallbackTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>, extraArguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>, prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>, instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn get_ArgumentTarget() -> __il::Gc<crate::System::Type>;
            inst fn get_ExtraArguments() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>;
            inst fn get_GameObjectCreationParameters() -> __il::Gc<crate::Zenject::GameObjectCreationParameters>;
        }
    }
}
