use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IPrefabInstantiator")]
cordl_type! {
    #[il2cpp("Zenject", "IPrefabInstantiator", feature = "Zenject+IPrefabInstantiator")]
    interface IPrefabInstantiator, contract = IPrefabInstantiator_Methods {
        methods {
            virtual(4) fn GetPrefab() -> __il::Gc<crate::UnityEngine::Object>;
            virtual(3) fn Instantiate(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>) -> __il::Gc<crate::UnityEngine::GameObject>;
            virtual(0) fn get_ArgumentTarget() -> __il::Gc<crate::System::Type>;
            virtual(1) fn get_ExtraArguments() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>;
            virtual(2) fn get_GameObjectCreationParameters() -> __il::Gc<crate::Zenject::GameObjectCreationParameters>;
        }
    }
}
