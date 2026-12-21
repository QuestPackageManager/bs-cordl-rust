use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+AddToExistingGameObjectComponentProvider")]
cordl_type! {
    #[il2cpp("Zenject", "AddToExistingGameObjectComponentProvider", feature = "Zenject+AddToExistingGameObjectComponentProvider")]
    class AddToExistingGameObjectComponentProvider: crate::Zenject::AddToGameObjectComponentProviderBase {
        fields {
            pub _gameObject: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            virtual(9) fn GetGameObject(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::UnityEngine::GameObject>;
            ctor fn New(gameObject: __il::Gc<crate::UnityEngine::GameObject>, container: __il::Gc<crate::Zenject::DiContainer>, componentType: __il::Gc<crate::System::Type>, extraArguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>, concreteIdentifier: __il::Gc<__il::Il2CppObject>, instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor(gameObject: __il::Gc<crate::UnityEngine::GameObject>, container: __il::Gc<crate::Zenject::DiContainer>, componentType: __il::Gc<crate::System::Type>, extraArguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>, concreteIdentifier: __il::Gc<__il::Il2CppObject>, instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>) = ".ctor";
            virtual(8) fn get_ShouldToggleActive() -> bool;
        }
    }
}
