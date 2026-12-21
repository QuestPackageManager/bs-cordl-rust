use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+AddToNewGameObjectComponentProvider")]
cordl_type! {
    #[il2cpp("Zenject", "AddToNewGameObjectComponentProvider", feature = "Zenject+AddToNewGameObjectComponentProvider")]
    class AddToNewGameObjectComponentProvider: crate::Zenject::AddToGameObjectComponentProviderBase {
        fields {
            pub _gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>,
        }
        methods {
            virtual(9) fn GetGameObject(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::UnityEngine::GameObject>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, componentType: __il::Gc<crate::System::Type>, extraArguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, concreteIdentifier: __il::Gc<__il::Il2CppObject>, instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, componentType: __il::Gc<crate::System::Type>, extraArguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, concreteIdentifier: __il::Gc<__il::Il2CppObject>, instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>) = ".ctor";
            virtual(8) fn get_ShouldToggleActive() -> bool;
        }
    }
}
