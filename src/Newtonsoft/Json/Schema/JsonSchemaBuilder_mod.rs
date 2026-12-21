use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+JsonSchemaBuilder")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "JsonSchemaBuilder", feature = "Newtonsoft+Json+Schema+JsonSchemaBuilder")]
    class JsonSchemaBuilder: __il::Il2CppObject {
        fields {
            pub _stack: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>,
            pub _resolver: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaResolver>,
            pub _documentSchemas: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>,
            pub _currentSchema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>,
            pub _rootSchema: __il::Gc<crate::Newtonsoft::Json::Linq::JObject>,
        }
        methods {
            inst fn BuildSchema(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>;
            static fn MapType_Il2CppString0(_cordl_type: __il::Gc<__il::Il2CppString>) -> crate::Newtonsoft::Json::Schema::JsonSchemaType = "MapType";
            static fn MapType_JsonSchemaType1(_cordl_type: crate::Newtonsoft::Json::Schema::JsonSchemaType) -> __il::Gc<__il::Il2CppString> = "MapType";
            ctor fn New(resolver: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaResolver>);
            inst fn Pop() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>;
            inst fn ProcessAdditionalItems(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn ProcessAdditionalProperties(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn ProcessEnum(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn ProcessExtends(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn ProcessItems(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn ProcessProperties(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>;
            inst fn ProcessSchemaProperties(schemaObject: __il::Gc<crate::Newtonsoft::Json::Linq::JObject>);
            inst fn ProcessType(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<crate::Newtonsoft::Json::Schema::JsonSchemaType>;
            inst fn Push(value: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            inst fn Read(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>;
            inst fn ResolveReferences(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>;
            inst fn UnescapeReference(reference: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(resolver: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaResolver>) = ".ctor";
            inst fn get_CurrentSchema() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>;
        }
    }
}
