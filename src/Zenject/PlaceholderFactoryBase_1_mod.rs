use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PlaceholderFactoryBase_1")]
cordl_type! {
    #[il2cpp("Zenject", "PlaceholderFactoryBase`1", feature = "Zenject+PlaceholderFactoryBase_1")]
    class PlaceholderFactoryBase_1<TValue>: __il::Il2CppObject, contract = PlaceholderFactoryBase_1_Methods {
        implements {
            crate::Zenject::IPlaceholderFactory,
            crate::Zenject::IValidatable,
        }
        fields {
            pub _provider: __il::Gc<crate::Zenject::IProvider>,
            pub _injectContext: __il::Gc<crate::Zenject::InjectContext>,
        }
        methods {
            inst fn Construct(provider: __il::Gc<crate::Zenject::IProvider>, injectContext: __il::Gc<crate::Zenject::InjectContext>);
            inst fn CreateInternal(extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>) -> TValue;
            ctor fn New();
            virtual(5) fn Validate();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenInjectMethod0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
            abstract(6) fn get_ParamTypes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
        }
    }
}
