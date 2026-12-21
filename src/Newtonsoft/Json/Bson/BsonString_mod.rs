use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonString")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonString", feature = "Newtonsoft+Json+Bson+BsonString")]
    class BsonString: crate::Newtonsoft::Json::Bson::BsonValue, fields_at = 0x2c {
        fields {
            pub _ByteCount_k__BackingField: i32,
            pub _IncludeLength_k__BackingField: bool,
        }
        methods {
            ctor fn New(value: __il::Gc<__il::Il2CppObject>, includeLength: bool);
            inst fn _ctor(value: __il::Gc<__il::Il2CppObject>, includeLength: bool) = ".ctor";
            inst fn get_ByteCount() -> i32;
            inst fn get_IncludeLength() -> bool;
            inst fn set_ByteCount(value: i32);
        }
    }
}
