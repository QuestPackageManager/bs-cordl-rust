use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+JsonSchemaWriter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "JsonSchemaWriter", feature = "Newtonsoft+Json+Schema+JsonSchemaWriter")]
    class JsonSchemaWriter: __il::Il2CppObject {
        fields {
            pub _writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>,
            pub _resolver: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaResolver>,
        }
        methods {
            ctor fn New(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, resolver: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaResolver>);
            inst fn ReferenceOrWriteSchema(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            inst fn WriteItems(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            inst fn WritePropertyIfNotNull(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, propertyName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            inst fn WriteSchema(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            inst fn WriteSchemaDictionaryIfNotNull(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, propertyName: __il::Gc<__il::Il2CppString>, properties: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>);
            inst fn WriteType(propertyName: __il::Gc<__il::Il2CppString>, writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, _cordl_type: crate::Newtonsoft::Json::Schema::JsonSchemaType);
            inst fn _ctor(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, resolver: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaResolver>) = ".ctor";
        }
    }
}
