use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PrefabGameObjectProvider")]
cordl_type! {
    #[il2cpp("Zenject", "PrefabGameObjectProvider", feature = "Zenject+PrefabGameObjectProvider")]
    class PrefabGameObjectProvider: __il::Il2CppObject {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _prefabCreator: __il::Gc<crate::Zenject::IPrefabInstantiator>,
        }
        methods {
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            ctor fn New(prefabCreator: __il::Gc<crate::Zenject::IPrefabInstantiator>);
            inst fn _ctor(prefabCreator: __il::Gc<crate::Zenject::IPrefabInstantiator>) = ".ctor";
            inst fn get_IsCached() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
