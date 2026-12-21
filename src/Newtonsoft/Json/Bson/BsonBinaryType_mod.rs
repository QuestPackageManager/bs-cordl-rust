use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonBinaryType")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonBinaryType")]
    enum BsonBinaryType: u8 {
        Binary = 0u8,
        BinaryOld = 2u8,
        Function = 1u8,
        Md5 = 5u8,
        UserDefined = 128u8,
        Uuid = 4u8,
        UuidOld = 3u8,
    }
}
