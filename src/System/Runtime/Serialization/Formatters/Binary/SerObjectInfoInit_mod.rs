use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+SerObjectInfoInit")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "SerObjectInfoInit", feature = "System+Runtime+Serialization+Formatters+Binary+SerObjectInfoInit")]
    class SerObjectInfoInit: __il::Il2CppObject {
        fields {
            pub seenBeforeTable: __il::Gc<crate::System::Collections::Hashtable>,
            pub objectInfoIdCount: i32,
            pub oiPool: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerStack>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
