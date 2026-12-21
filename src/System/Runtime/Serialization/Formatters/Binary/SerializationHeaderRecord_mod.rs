use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+SerializationHeaderRecord"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "SerializationHeaderRecord", feature = "System+Runtime+Serialization+Formatters+Binary+SerializationHeaderRecord")]
    class SerializationHeaderRecord: __il::Il2CppObject {
        fields {
            pub binaryFormatterMajorVersion: i32,
            pub binaryFormatterMinorVersion: i32,
            pub binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum,
            pub topId: i32,
            pub headerId: i32,
            pub majorVersion: i32,
            pub minorVersion: i32,
        }
        methods {
            inst fn Dump();
            static fn GetInt32(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32) -> i32;
            ctor fn New_0();
            ctor fn New_BinaryHeaderEnum_i32_i32_i32_i32_1(binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum, topId: i32, headerId: i32, majorVersion: i32, minorVersion: i32);
            inst fn Read(input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>);
            inst fn Write(sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_BinaryHeaderEnum_i32_i32_i32_i32_1(binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum, topId: i32, headerId: i32, majorVersion: i32, minorVersion: i32) = ".ctor";
        }
    }
}
