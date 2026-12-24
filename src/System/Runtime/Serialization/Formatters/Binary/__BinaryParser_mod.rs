use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+__BinaryParser")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "__BinaryParser", feature = "System+Runtime+Serialization+Formatters+Binary+__BinaryParser")]
    class __BinaryParser: __il::Il2CppObject {
        fields {
            pub objectReader: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader>,
            pub input: __il::Gc<crate::System::IO::Stream>,
            pub topId: i64,
            pub headerId: i64,
            pub objectMapIdTable: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SizedArray>,
            pub assemIdToAssemblyTable: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SizedArray>,
            pub stack: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerStack>,
            pub expectedType: crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum,
            pub expectedTypeInformation: __il::Gc<__il::Il2CppObject>,
            pub PRS: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>,
            pub systemAssemblyInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryAssemblyInfo>,
            pub dataReader: __il::Gc<crate::System::IO::BinaryReader>,
            pub opPool: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerStack>,
            pub binaryObject: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryObject>,
            pub bowm: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryObjectWithMap>,
            pub bowmt: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryObjectWithMapTyped>,
            pub objectString: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryObjectString>,
            pub crossAppDomainString: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryCrossAppDomainString>,
            pub memberPrimitiveTyped: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::MemberPrimitiveTyped>,
            pub byteBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub memberPrimitiveUnTyped: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::MemberPrimitiveUnTyped>,
            pub memberReference: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::MemberReference>,
            pub objectNull: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectNull>,
        }
        methods {
            inst fn GetOp() -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectProgress>;
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, objectReader: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader>);
            inst fn PutOp(op: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectProgress>);
            inst fn ReadArray(binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum);
            inst fn ReadArrayAsBytes(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn ReadAssembly(binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum);
            inst fn ReadBegin();
            inst fn ReadBoolean() -> bool;
            inst fn ReadByte() -> u8;
            inst fn ReadBytes_Il2CppArray_i32_i32_1(byteA: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) = "ReadBytes";
            inst fn ReadBytes_i32_0(length: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "ReadBytes";
            inst fn ReadChar() -> __il::Il2CppChar;
            inst fn ReadChars(length: i32) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            inst fn ReadCrossAppDomainMap();
            inst fn ReadDateTime() -> crate::System::DateTime;
            inst fn ReadDecimal() -> crate::System::Decimal;
            inst fn ReadDouble() -> f64;
            inst fn ReadEnd();
            inst fn ReadInt16() -> i16;
            inst fn ReadInt32() -> i32;
            inst fn ReadInt64() -> i64;
            inst fn ReadMemberPrimitiveTyped();
            inst fn ReadMemberPrimitiveUnTyped();
            inst fn ReadMemberReference();
            inst fn ReadMessageEnd();
            inst fn ReadObject();
            inst fn ReadObjectNull(binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum);
            inst fn ReadObjectString(binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum);
            inst fn ReadObjectWithMapTyped_BinaryHeaderEnum0(binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum) = "ReadObjectWithMapTyped";
            inst fn ReadObjectWithMapTyped_BinaryObjectWithMapTyped1(record: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryObjectWithMapTyped>) = "ReadObjectWithMapTyped";
            inst fn ReadObjectWithMap_BinaryHeaderEnum0(binaryHeaderEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryHeaderEnum) = "ReadObjectWithMap";
            inst fn ReadObjectWithMap_BinaryObjectWithMap1(record: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryObjectWithMap>) = "ReadObjectWithMap";
            inst fn ReadSByte() -> i8;
            inst fn ReadSerializationHeaderRecord();
            inst fn ReadSingle() -> f32;
            inst fn ReadString() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadTimeSpan() -> crate::System::TimeSpan;
            inst fn ReadUInt16() -> u16;
            inst fn ReadUInt32() -> u32;
            inst fn ReadUInt64() -> u64;
            inst fn ReadValue(code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE) -> __il::Gc<__il::Il2CppObject>;
            inst fn Run();
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, objectReader: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader>) = ".ctor";
            inst fn get_AssemIdToAssemblyTable() -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SizedArray>;
            inst fn get_ObjectMapIdTable() -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SizedArray>;
            inst fn get_SystemAssemblyInfo() -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryAssemblyInfo>;
            inst fn get_prs() -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>;
        }
    }
}
