use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Positions")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Positions", feature = "System+Xml+Schema+Positions")]
    class Positions: __il::Il2CppObject {
        fields {
            pub positions: __il::Gc<crate::System::Collections::ArrayList>,
        }
        methods {
            inst fn Add(symbol: i32, particle: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(pos: i32) -> crate::System::Xml::Schema::Position;
        }
    }
}
