use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IFactoryProviderBase_1")]
cordl_type! {
    #[il2cpp("Zenject", "IFactoryProviderBase`1", feature = "Zenject+IFactoryProviderBase_1")]
    class IFactoryProviderBase_1<TContract>: __il::Il2CppObject, contract = IFactoryProviderBase_1_Methods {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _FactoryId_k__BackingField: crate::System::Guid,
            pub _Container_k__BackingField: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            abstract(8) fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, factoryId: crate::System::Guid);
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, factoryId: crate::System::Guid) = ".ctor";
            inst fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn get_FactoryId() -> crate::System::Guid;
            inst fn get_IsCached() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
            inst fn set_Container(value: __il::Gc<crate::Zenject::DiContainer>);
            inst fn set_FactoryId(value: crate::System::Guid);
        }
    }
}
