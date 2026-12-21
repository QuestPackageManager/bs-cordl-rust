use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryObject")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryObject", feature = "System+Runtime+Serialization+Formatters+Binary+BinaryObject")]
    class BinaryObject: __il::Il2CppObject {
        fields {
            pub objectId: i32,
            pub mapId: i32,
        }
        methods {
            inst fn Dump();
            ctor fn New();
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>);
            inst fn Set(objectId: i32, mapId: i32);
            inst fn Write(sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
