use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+__BinaryWriter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "__BinaryWriter", feature = "System+Runtime+Serialization+Formatters+Binary+__BinaryWriter")]
    class __BinaryWriter: __il::Il2CppObject {
        fields {
            pub sout: __il::Gc<crate::System::IO::Stream>,
            pub formatterTypeStyle: crate::System::Runtime::Serialization::Formatters::FormatterTypeStyle,
            pub objectMapTable: __il::Gc<crate::System::Collections::Hashtable>,
            pub objectWriter: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectWriter>,
            pub dataWriter: __il::Gc<crate::System::IO::BinaryWriter>,
            pub m_nestedObjectCount: i32,
            pub nullCount: i32,
            pub binaryMethodCall: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryMethodCall>,
            pub binaryMethodReturn: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryMethodReturn>,
            pub binaryObject: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryObject>,
            pub binaryObjectWithMap: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryObjectWithMap>,
            pub binaryObjectWithMapTyped: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryObjectWithMapTyped>,
            pub binaryObjectString: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryObjectString>,
            pub binaryArray: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryArray>,
            pub byteBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub chunkSize: i32,
            pub memberPrimitiveUnTyped: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::MemberPrimitiveUnTyped>,
            pub memberPrimitiveTyped: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::MemberPrimitiveTyped>,
            pub objectNull: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectNull>,
            pub memberReference: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::MemberReference>,
            pub binaryAssembly: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryAssembly>,
        }
        methods {
            inst fn InternalWriteItemNull();
            ctor fn New(sout: __il::Gc<crate::System::IO::Stream>, objectWriter: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectWriter>, formatterTypeStyle: crate::System::Runtime::Serialization::Formatters::FormatterTypeStyle);
            inst fn WriteArrayAsBytes(array: __il::Gc<crate::System::Array>, typeLength: i32);
            inst fn WriteAssembly(_cordl_type: __il::Gc<crate::System::Type>, assemblyString: __il::Gc<__il::Il2CppString>, assemId: i32, isNew: bool);
            inst fn WriteBegin();
            inst fn WriteBoolean(value: bool);
            inst fn WriteByte(value: u8);
            inst fn WriteBytes_Il2CppArray0(value: __il::Gc<__il::Il2CppArray<u8>>) = "WriteBytes";
            inst fn WriteBytes_i32_i32_1(byteA: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) = "WriteBytes";
            inst fn WriteChar(value: __il::Il2CppChar);
            inst fn WriteChars(value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>);
            inst fn WriteDateTime(value: crate::System::DateTime);
            inst fn WriteDecimal(value: crate::System::Decimal);
            inst fn WriteDelayedNullItem();
            inst fn WriteDouble(value: f64);
            inst fn WriteEnd();
            inst fn WriteInt16(value: i16);
            inst fn WriteInt32(value: i32);
            inst fn WriteInt64(value: i64);
            inst fn WriteItem(itemNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, value: __il::Gc<__il::Il2CppObject>);
            inst fn WriteItemEnd();
            inst fn WriteItemObjectRef(nameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, idRef: i32);
            inst fn WriteJaggedArray(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, arrayNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, arrayElemTypeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, length: i32, lowerBound: i32);
            inst fn WriteMember(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, value: __il::Gc<__il::Il2CppObject>);
            inst fn WriteMemberNested(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>);
            inst fn WriteMemberObjectRef(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, idRef: i32);
            inst fn WriteMemberString(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, value: __il::Gc<__il::Il2CppString>);
            inst fn WriteMethodCall();
            inst fn WriteMethodReturn();
            inst fn WriteNullItem(itemNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>);
            inst fn WriteNullMember(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>);
            inst fn WriteObject(nameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, numMembers: i32, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, memberObjectInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>>>);
            inst fn WriteObjectByteArray(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, arrayNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, arrayElemTypeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, length: i32, lowerBound: i32, byteA: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn WriteObjectEnd(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>);
            inst fn WriteObjectString(objectId: i32, value: __il::Gc<__il::Il2CppString>);
            inst fn WriteRectangleArray(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, arrayNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, arrayElemTypeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, rank: i32, lengthA: __il::Gc<__il::Il2CppArray<i32>>, lowerBoundA: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn WriteSByte(value: i8);
            inst fn WriteSerializationHeader(topId: i32, headerId: i32, minorVersion: i32, majorVersion: i32);
            inst fn WriteSerializationHeaderEnd();
            inst fn WriteSingle(value: f32);
            inst fn WriteSingleArray(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, arrayNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, arrayElemTypeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, length: i32, lowerBound: i32, array: __il::Gc<crate::System::Array>);
            inst fn WriteString(value: __il::Gc<__il::Il2CppString>);
            inst fn WriteTimeSpan(value: crate::System::TimeSpan);
            inst fn WriteUInt16(value: u16);
            inst fn WriteUInt32(value: u32);
            inst fn WriteUInt64(value: u64);
            inst fn WriteValue(code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(sout: __il::Gc<crate::System::IO::Stream>, objectWriter: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectWriter>, formatterTypeStyle: crate::System::Runtime::Serialization::Formatters::FormatterTypeStyle) = ".ctor";
        }
    }
}
