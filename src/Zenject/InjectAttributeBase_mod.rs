use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InjectAttributeBase")]
cordl_type! {
    #[il2cpp("Zenject", "InjectAttributeBase", feature = "Zenject+InjectAttributeBase")]
    class InjectAttributeBase: crate::Zenject::Internal::PreserveAttribute, contract = InjectAttributeBase_Methods {
        fields {
            pub _Optional_k__BackingField: bool,
            pub _Id_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _Source_k__BackingField: crate::Zenject::InjectSources,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Id() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Optional() -> bool;
            inst fn get_Source() -> crate::Zenject::InjectSources;
            inst fn set_Id(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_Optional(value: bool);
            inst fn set_Source(value: crate::Zenject::InjectSources);
        }
    }
}
