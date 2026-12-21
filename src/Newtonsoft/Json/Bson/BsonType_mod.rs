use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonType")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonType")]
    enum BsonType: i8 {
        Array = 4i8,
        Binary = 5i8,
        Boolean = 8i8,
        Code = 13i8,
        CodeWScope = 15i8,
        Date = 9i8,
        Integer = 16i8,
        Long = 18i8,
        MaxKey = 127i8,
        MinKey = -1i8,
        Null = 10i8,
        Number = 1i8,
        Object = 3i8,
        Oid = 7i8,
        Reference = 12i8,
        Regex = 11i8,
        String = 2i8,
        Symbol = 14i8,
        TimeStamp = 17i8,
        Undefined = 6i8,
    }
}
