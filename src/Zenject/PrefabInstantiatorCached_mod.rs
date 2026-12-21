use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PrefabInstantiatorCached")]
cordl_type! {
    #[il2cpp("Zenject", "PrefabInstantiatorCached", feature = "Zenject+PrefabInstantiatorCached")]
    class PrefabInstantiatorCached: __il::Il2CppObject {
        implements {
            crate::Zenject::IPrefabInstantiator,
        }
        fields {
            pub _subInstantiator: __il::Gc<crate::Zenject::IPrefabInstantiator>,
            pub _gameObject: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            inst fn GetPrefab() -> __il::Gc<crate::UnityEngine::Object>;
            inst fn Instantiate(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>) -> __il::Gc<crate::UnityEngine::GameObject>;
            ctor fn New(subInstantiator: __il::Gc<crate::Zenject::IPrefabInstantiator>);
            inst fn _ctor(subInstantiator: __il::Gc<crate::Zenject::IPrefabInstantiator>) = ".ctor";
            inst fn get_ArgumentTarget() -> __il::Gc<crate::System::Type>;
            inst fn get_ExtraArguments() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>;
            inst fn get_GameObjectCreationParameters() -> __il::Gc<crate::Zenject::GameObjectCreationParameters>;
        }
    }
}
