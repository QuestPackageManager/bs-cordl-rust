use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonToken")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonToken", feature = "Newtonsoft+Json+Bson+BsonToken")]
    class BsonToken: __il::Il2CppObject, contract = BsonToken_Methods {
        fields {
            pub _Parent_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>,
            pub _CalculatedSize_k__BackingField: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_CalculatedSize() -> i32;
            inst fn get_Parent() -> __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>;
            abstract(4) fn get_Type() -> crate::Newtonsoft::Json::Bson::BsonType;
            inst fn set_CalculatedSize(value: i32);
            inst fn set_Parent(value: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>);
        }
    }
}
