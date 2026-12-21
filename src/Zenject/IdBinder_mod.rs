use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IdBinder")]
cordl_type! {
    #[il2cpp("Zenject", "IdBinder", feature = "Zenject+IdBinder")]
    class IdBinder: __il::Il2CppObject {
        fields {
            pub _bindInfo: __il::Gc<crate::Zenject::BindInfo>,
        }
        methods {
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn WithId(identifier: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
        }
    }
}
