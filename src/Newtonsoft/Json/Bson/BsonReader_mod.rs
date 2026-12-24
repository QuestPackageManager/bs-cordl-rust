use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonReader")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonReader", feature = "Newtonsoft+Json+Bson+BsonReader")]
    class BsonReader: crate::Newtonsoft::Json::JsonReader {
        fields {
            pub _reader: __il::Gc<crate::System::IO::BinaryReader>,
            pub _stack: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Bson::BsonReader_ContainerContext>>>,
            pub _byteBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _charBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _currentElementType: crate::Newtonsoft::Json::Bson::BsonType,
            pub _bsonReaderState: crate::Newtonsoft::Json::Bson::BsonReader_BsonReaderState,
            pub _currentContext: __il::Gc<crate::Newtonsoft::Json::Bson::BsonReader_ContainerContext>,
            pub _readRootValueAsArray: bool,
            pub _jsonNet35BinaryCompatibility: bool,
            pub _dateTimeKindHandling: crate::System::DateTimeKind,
        }
        consts {
            MaxCharBytesSize: i32 = 128i32;
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Bson+BsonReader+BsonReaderState")]
            pub BsonReaderState = crate::Newtonsoft::Json::Bson::BsonReader_BsonReaderState;
            #[cfg(feature = "Newtonsoft+Json+Bson+BsonReader+ContainerContext")]
            pub ContainerContext = crate::Newtonsoft::Json::Bson::BsonReader_ContainerContext;
        }
        methods {
            inst fn BytesInSequence(b: u8) -> i32;
            virtual(31) fn Close();
            inst fn EnsureBuffers();
            inst fn GetLastFullCharStop(start: i32) -> i32;
            inst fn GetString(length: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn MovePosition(count: i32);
            ctor fn New_BinaryReader1(reader: __il::Gc<crate::System::IO::BinaryReader>);
            ctor fn New_BinaryReader__cordl_bool_DateTimeKind3(reader: __il::Gc<crate::System::IO::BinaryReader>, readRootValueAsArray: bool, dateTimeKindHandling: crate::System::DateTimeKind);
            ctor fn New_Stream0(stream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_Stream__cordl_bool_DateTimeKind2(stream: __il::Gc<crate::System::IO::Stream>, readRootValueAsArray: bool, dateTimeKindHandling: crate::System::DateTimeKind);
            inst fn PopContext();
            inst fn PushContext(newContext: __il::Gc<crate::Newtonsoft::Json::Bson::BsonReader_ContainerContext>);
            virtual(21) fn Read() -> bool;
            inst fn ReadBinary(binaryType: __il::ByRefMut<crate::Newtonsoft::Json::Bson::BsonBinaryType>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ReadByte() -> u8;
            inst fn ReadBytes(count: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ReadCodeWScope() -> bool;
            inst fn ReadDouble() -> f64;
            inst fn ReadElement() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadInt32() -> i32;
            inst fn ReadInt64() -> i64;
            inst fn ReadLengthString() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadNormal() -> bool;
            inst fn ReadReference() -> bool;
            inst fn ReadString() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadType_1() -> crate::Newtonsoft::Json::Bson::BsonType = "ReadType";
            inst fn ReadType_BsonType0(_cordl_type: crate::Newtonsoft::Json::Bson::BsonType) = "ReadType";
            inst fn _ctor_BinaryReader1(reader: __il::Gc<crate::System::IO::BinaryReader>) = ".ctor";
            inst fn _ctor_BinaryReader__cordl_bool_DateTimeKind3(reader: __il::Gc<crate::System::IO::BinaryReader>, readRootValueAsArray: bool, dateTimeKindHandling: crate::System::DateTimeKind) = ".ctor";
            inst fn _ctor_Stream0(stream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_Stream__cordl_bool_DateTimeKind2(stream: __il::Gc<crate::System::IO::Stream>, readRootValueAsArray: bool, dateTimeKindHandling: crate::System::DateTimeKind) = ".ctor";
            inst fn get_DateTimeKindHandling() -> crate::System::DateTimeKind;
            inst fn get_JsonNet35BinaryCompatibility() -> bool;
            inst fn get_ReadRootValueAsArray() -> bool;
            inst fn set_DateTimeKindHandling(value: crate::System::DateTimeKind);
            inst fn set_JsonNet35BinaryCompatibility(value: bool);
            inst fn set_ReadRootValueAsArray(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonReader+BsonReaderState")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonReader/BsonReaderState")]
    enum BsonReader_BsonReaderState: i32 {
        CodeWScopeCode = 5i32,
        CodeWScopeScope = 6i32,
        CodeWScopeScopeEnd = 8i32,
        CodeWScopeScopeObject = 7i32,
        CodeWScopeStart = 4i32,
        Normal = 0i32,
        ReferenceId = 3i32,
        ReferenceRef = 2i32,
        ReferenceStart = 1i32,
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonReader+ContainerContext")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonReader/ContainerContext", feature = "Newtonsoft+Json+Bson+BsonReader+ContainerContext")]
    class BsonReader_ContainerContext: __il::Il2CppObject {
        fields {
            pub Type: crate::Newtonsoft::Json::Bson::BsonType,
            pub Length: i32,
            pub Position: i32,
        }
        methods {
            ctor fn New(_cordl_type: crate::Newtonsoft::Json::Bson::BsonType);
            inst fn _ctor(_cordl_type: crate::Newtonsoft::Json::Bson::BsonType) = ".ctor";
        }
    }
}
