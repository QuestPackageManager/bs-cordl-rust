use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Position")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Position", feature = "System+Xml+Schema+Position")]
    struct Position {
        fields {
            pub symbol: i32,
            pub particle: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor(symbol: i32, particle: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
