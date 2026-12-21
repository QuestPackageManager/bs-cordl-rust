use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+EntityKeyMemberConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "EntityKeyMemberConverter", feature = "Newtonsoft+Json+Converters+EntityKeyMemberConverter")]
    class EntityKeyMemberConverter: crate::Newtonsoft::Json::JsonConverter {
        consts {
            EntityKeyMemberFullTypeName: &'static str = "System.Data.EntityKeyMember";
            KeyPropertyName: &'static str = "Key";
            TypePropertyName: &'static str = "Type";
            ValuePropertyName: &'static str = "Value";
        }
        methods {
            virtual(6) fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            static fn EnsureReflectionObject(objectType: __il::Gc<crate::System::Type>);
            ctor fn New();
            static fn ReadAndAssertProperty(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, propertyName: __il::Gc<__il::Il2CppString>);
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
