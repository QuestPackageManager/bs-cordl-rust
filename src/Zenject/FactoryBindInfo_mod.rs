use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryBindInfo")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryBindInfo", feature = "Zenject+FactoryBindInfo")]
    class FactoryBindInfo: __il::Il2CppObject {
        fields {
            pub _FactoryType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _ProviderFunc_k__BackingField: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::Zenject::IProvider>>>,
            pub _Arguments_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>,
        }
        methods {
            ctor fn New(factoryType: __il::Gc<crate::System::Type>);
            inst fn _ctor(factoryType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Arguments() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>;
            inst fn get_FactoryType() -> __il::Gc<crate::System::Type>;
            inst fn get_ProviderFunc() -> __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::Zenject::IProvider>>>;
            inst fn set_Arguments(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>);
            inst fn set_FactoryType(value: __il::Gc<crate::System::Type>);
            inst fn set_ProviderFunc(value: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::Zenject::IProvider>>>);
        }
    }
}
