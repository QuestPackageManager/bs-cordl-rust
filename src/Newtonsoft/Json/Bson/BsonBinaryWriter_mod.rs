use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonBinaryWriter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonBinaryWriter", feature = "Newtonsoft+Json+Bson+BsonBinaryWriter")]
    class BsonBinaryWriter: __il::Il2CppObject {
        fields {
            pub _writer: __il::Gc<crate::System::IO::BinaryWriter>,
            pub _largeByteBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _DateTimeKindHandling_k__BackingField: crate::System::DateTimeKind,
        }
        methods {
            inst fn CalculateSizeWithLength(stringByteCount: i32, includeSize: bool) -> i32;
            inst fn CalculateSize_BsonToken1(t: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>) -> i32 = "CalculateSize";
            inst fn CalculateSize_i32_0(stringByteCount: i32) -> i32 = "CalculateSize";
            inst fn Close();
            inst fn Flush();
            ctor fn New(writer: __il::Gc<crate::System::IO::BinaryWriter>);
            inst fn WriteString(s: __il::Gc<__il::Il2CppString>, byteCount: i32, calculatedlengthPrefix: crate::System::Nullable_1<i32>);
            inst fn WriteToken(t: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>);
            inst fn WriteTokenInternal(t: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>);
            inst fn WriteUtf8Bytes(s: __il::Gc<__il::Il2CppString>, byteCount: i32);
            inst fn _ctor(writer: __il::Gc<crate::System::IO::BinaryWriter>) = ".ctor";
            inst fn get_DateTimeKindHandling() -> crate::System::DateTimeKind;
            inst fn set_DateTimeKindHandling(value: crate::System::DateTimeKind);
        }
    }
}
