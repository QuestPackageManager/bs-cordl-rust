use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryObjectString")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryObjectString", feature = "System+Runtime+Serialization+Formatters+Binary+BinaryObjectString")]
    class BinaryObjectString: __il::Il2CppObject {
        fields {
            pub objectId: i32,
            pub value: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Dump();
            ctor fn New();
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>);
            inst fn Set(objectId: i32, value: __il::Gc<__il::Il2CppString>);
            inst fn Write(sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
