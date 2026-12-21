use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonBinary")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonBinary", feature = "Newtonsoft+Json+Bson+BsonBinary")]
    class BsonBinary: crate::Newtonsoft::Json::Bson::BsonValue, fields_at = 0x29 {
        fields {
            pub _BinaryType_k__BackingField: crate::Newtonsoft::Json::Bson::BsonBinaryType,
        }
        methods {
            ctor fn New(value: __il::Gc<__il::Il2CppArray<u8>>, binaryType: crate::Newtonsoft::Json::Bson::BsonBinaryType);
            inst fn _ctor(value: __il::Gc<__il::Il2CppArray<u8>>, binaryType: crate::Newtonsoft::Json::Bson::BsonBinaryType) = ".ctor";
            inst fn get_BinaryType() -> crate::Newtonsoft::Json::Bson::BsonBinaryType;
            inst fn set_BinaryType(value: crate::Newtonsoft::Json::Bson::BsonBinaryType);
        }
    }
}
