use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonObjectId")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonObjectId", feature = "Newtonsoft+Json+Bson+BsonObjectId")]
    class BsonObjectId: __il::Il2CppObject {
        fields {
            pub _Value_k__BackingField: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New(value: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(value: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Value() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
