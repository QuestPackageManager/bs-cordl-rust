use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonObject")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonObject", feature = "Newtonsoft+Json+Bson+BsonObject")]
    class BsonObject: crate::Newtonsoft::Json::Bson::BsonToken {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Bson::BsonProperty>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Bson::BsonProperty>>>,
        }
        methods {
            inst fn Add(name: __il::Gc<__il::Il2CppString>, token: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::Newtonsoft::Json::Bson::BsonProperty>>>;
            ctor fn New();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Type() -> crate::Newtonsoft::Json::Bson::BsonType;
        }
    }
}
