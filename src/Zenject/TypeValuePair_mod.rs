use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+TypeValuePair")]
cordl_type! {
    #[il2cpp("Zenject", "TypeValuePair", feature = "Zenject+TypeValuePair")]
    struct TypeValuePair {
        fields {
            pub Type: __il::Gc<crate::System::Type>,
            pub Value: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
