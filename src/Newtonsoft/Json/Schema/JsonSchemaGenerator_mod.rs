use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+JsonSchemaGenerator")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "JsonSchemaGenerator", feature = "Newtonsoft+Json+Schema+JsonSchemaGenerator")]
    class JsonSchemaGenerator: __il::Il2CppObject {
        fields {
            pub _UndefinedSchemaIdHandling_k__BackingField: crate::Newtonsoft::Json::Schema::UndefinedSchemaIdHandling,
            pub _contractResolver: __il::Gc<crate::Newtonsoft::Json::Serialization::IContractResolver>,
            pub _resolver: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaResolver>,
            pub _stack: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaGenerator_TypeSchema>>>,
            pub _currentSchema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Schema+JsonSchemaGenerator+TypeSchema")]
            pub TypeSchema = crate::Newtonsoft::Json::Schema::JsonSchemaGenerator_TypeSchema;
        }
        methods {
            inst fn AddNullType(_cordl_type: crate::Newtonsoft::Json::Schema::JsonSchemaType, valueRequired: crate::Newtonsoft::Json::Required) -> crate::Newtonsoft::Json::Schema::JsonSchemaType;
            inst fn GenerateISerializableContract(_cordl_type: __il::Gc<crate::System::Type>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonISerializableContract>);
            inst fn GenerateInternal(_cordl_type: __il::Gc<crate::System::Type>, valueRequired: crate::Newtonsoft::Json::Required, required: bool) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>;
            inst fn GenerateObjectSchema(_cordl_type: __il::Gc<crate::System::Type>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonObjectContract>);
            inst fn Generate_JsonSchemaResolver1(_cordl_type: __il::Gc<crate::System::Type>, resolver: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaResolver>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema> = "Generate";
            inst fn Generate_JsonSchemaResolver__cordl_bool3(_cordl_type: __il::Gc<crate::System::Type>, resolver: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaResolver>, rootSchemaNullable: bool) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema> = "Generate";
            inst fn Generate_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema> = "Generate";
            inst fn Generate__cordl_bool2(_cordl_type: __il::Gc<crate::System::Type>, rootSchemaNullable: bool) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema> = "Generate";
            inst fn GetDescription(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetJsonSchemaType(_cordl_type: __il::Gc<crate::System::Type>, valueRequired: crate::Newtonsoft::Json::Required) -> crate::Newtonsoft::Json::Schema::JsonSchemaType;
            inst fn GetTitle(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetTypeId(_cordl_type: __il::Gc<crate::System::Type>, explicitOnly: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn HasFlag_DefaultValueHandling_DefaultValueHandling0(value: crate::Newtonsoft::Json::DefaultValueHandling, flag: crate::Newtonsoft::Json::DefaultValueHandling) -> bool = "HasFlag";
            static fn HasFlag_Nullable_1_JsonSchemaType1(value: crate::System::Nullable_1<crate::Newtonsoft::Json::Schema::JsonSchemaType>, flag: crate::Newtonsoft::Json::Schema::JsonSchemaType) -> bool = "HasFlag";
            ctor fn New();
            inst fn Pop() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaGenerator_TypeSchema>;
            inst fn Push(typeSchema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaGenerator_TypeSchema>);
            inst fn _ctor() = ".ctor";
            inst fn get_ContractResolver() -> __il::Gc<crate::Newtonsoft::Json::Serialization::IContractResolver>;
            inst fn get_CurrentSchema() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>;
            inst fn get_UndefinedSchemaIdHandling() -> crate::Newtonsoft::Json::Schema::UndefinedSchemaIdHandling;
            inst fn set_ContractResolver(value: __il::Gc<crate::Newtonsoft::Json::Serialization::IContractResolver>);
            inst fn set_UndefinedSchemaIdHandling(value: crate::Newtonsoft::Json::Schema::UndefinedSchemaIdHandling);
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+JsonSchemaGenerator+TypeSchema")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "JsonSchemaGenerator/TypeSchema", feature = "Newtonsoft+Json+Schema+JsonSchemaGenerator+TypeSchema")]
    class JsonSchemaGenerator_TypeSchema: __il::Il2CppObject {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
            pub _Schema_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>) = ".ctor";
            inst fn get_Schema() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
