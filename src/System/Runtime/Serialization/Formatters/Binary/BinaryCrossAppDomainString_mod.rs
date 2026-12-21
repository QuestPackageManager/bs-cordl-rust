use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryCrossAppDomainString"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryCrossAppDomainString", feature = "System+Runtime+Serialization+Formatters+Binary+BinaryCrossAppDomainString")]
    class BinaryCrossAppDomainString: __il::Il2CppObject {
        fields {
            pub objectId: i32,
            pub value: i32,
        }
        methods {
            inst fn Dump();
            ctor fn New();
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>);
            inst fn _ctor() = ".ctor";
        }
    }
}
