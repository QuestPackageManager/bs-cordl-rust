use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ObjectNull")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "ObjectNull", feature = "System+Runtime+Serialization+Formatters+Binary+ObjectNull")]
    class ObjectNull: __il::Il2CppObject {
        fields {
            pub nullCount: i32,
        }
        methods {
            inst fn Dump();
            ctor fn New();
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>, binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum);
            inst fn SetNullCount(nullCount: i32);
            inst fn Write(sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
