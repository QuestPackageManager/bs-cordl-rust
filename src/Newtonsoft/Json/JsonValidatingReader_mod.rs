use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonValidatingReader")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonValidatingReader", feature = "Newtonsoft+Json+JsonValidatingReader")]
    class JsonValidatingReader: crate::Newtonsoft::Json::JsonReader {
        implements {
            crate::Newtonsoft::Json::IJsonLineInfo,
        }
        fields {
            pub _reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>,
            pub _stack: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::Newtonsoft::Json::JsonValidatingReader_SchemaScope>>>,
            pub _schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>,
            pub _model: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>,
            pub _currentScope: __il::Gc<crate::Newtonsoft::Json::JsonValidatingReader_SchemaScope>,
            pub ValidationEventHandler: __il::Gc<crate::Newtonsoft::Json::Schema::ValidationEventHandler>,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+JsonValidatingReader+SchemaScope")]
            pub SchemaScope = crate::Newtonsoft::Json::JsonValidatingReader_SchemaScope;
        }
        methods {
            virtual(31) fn Close();
            static fn FloatingPointRemainder(dividend: f64, divisor: f64) -> f64;
            inst fn GetCurrentNodeSchemaType() -> crate::System::Nullable_1<crate::Newtonsoft::Json::Schema::JsonSchemaType>;
            inst fn IsPropertyDefinied(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>, propertyName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsZero(value: f64) -> bool;
            ctor fn New(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>);
            inst fn Newtonsoft_Json_IJsonLineInfo_HasLineInfo() -> bool = "Newtonsoft.Json.IJsonLineInfo.HasLineInfo";
            inst fn Newtonsoft_Json_IJsonLineInfo_get_LineNumber() -> i32 = "Newtonsoft.Json.IJsonLineInfo.get_LineNumber";
            inst fn Newtonsoft_Json_IJsonLineInfo_get_LinePosition() -> i32 = "Newtonsoft.Json.IJsonLineInfo.get_LinePosition";
            inst fn OnValidationEvent(exception: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaException>);
            inst fn Pop() -> __il::Gc<crate::Newtonsoft::Json::JsonValidatingReader_SchemaScope>;
            inst fn ProcessValue();
            inst fn Push(scope: __il::Gc<crate::Newtonsoft::Json::JsonValidatingReader_SchemaScope>);
            inst fn RaiseError(message: __il::Gc<__il::Il2CppString>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>);
            virtual(21) fn Read() -> bool;
            virtual(26) fn ReadAsBoolean() -> crate::System::Nullable_1<bool>;
            virtual(24) fn ReadAsBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(28) fn ReadAsDateTime() -> crate::System::Nullable_1<crate::System::DateTime>;
            virtual(29) fn ReadAsDateTimeOffset() -> crate::System::Nullable_1<crate::System::DateTimeOffset>;
            virtual(27) fn ReadAsDecimal() -> crate::System::Nullable_1<crate::System::Decimal>;
            virtual(25) fn ReadAsDouble() -> crate::System::Nullable_1<f64>;
            virtual(22) fn ReadAsInt32() -> crate::System::Nullable_1<i32>;
            virtual(23) fn ReadAsString() -> __il::Gc<__il::Il2CppString>;
            inst fn TestType(currentSchema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>, currentType: crate::Newtonsoft::Json::Schema::JsonSchemaType) -> bool;
            inst fn ValidateArray(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>) -> bool;
            inst fn ValidateBoolean(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>);
            inst fn ValidateCurrentToken();
            inst fn ValidateEndArray(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>);
            inst fn ValidateEndObject(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>);
            inst fn ValidateFloat(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>);
            inst fn ValidateInteger(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>);
            inst fn ValidateNotDisallowed(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>);
            inst fn ValidateNull(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>);
            inst fn ValidateObject(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>) -> bool;
            inst fn ValidatePropertyName(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>);
            inst fn ValidateString(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>);
            inst fn WriteToken(schemas: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>);
            inst fn _ctor(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) = ".ctor";
            inst fn add_ValidationEventHandler(value: __il::Gc<crate::Newtonsoft::Json::Schema::ValidationEventHandler>);
            inst fn get_CurrentMemberSchemas() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>;
            inst fn get_CurrentSchemas() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>;
            virtual(19) fn get_Depth() -> i32;
            virtual(20) fn get_Path() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_QuoteChar() -> __il::Il2CppChar;
            inst fn get_Reader() -> __il::Gc<crate::Newtonsoft::Json::JsonReader>;
            inst fn get_Schema() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>;
            virtual(16) fn get_TokenType() -> crate::Newtonsoft::Json::JsonToken;
            virtual(17) fn get_Value() -> __il::Gc<__il::Il2CppObject>;
            virtual(18) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            inst fn remove_ValidationEventHandler(value: __il::Gc<crate::Newtonsoft::Json::Schema::ValidationEventHandler>);
            virtual(15) fn set_QuoteChar(value: __il::Il2CppChar);
            inst fn set_Schema(value: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonValidatingReader+SchemaScope")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonValidatingReader/SchemaScope", feature = "Newtonsoft+Json+JsonValidatingReader+SchemaScope")]
    class JsonValidatingReader_SchemaScope: __il::Il2CppObject {
        fields {
            pub _tokenType: crate::Newtonsoft::Json::Linq::JTokenType,
            pub _schemas: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>,
            pub _requiredProperties: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, bool>>,
            pub _CurrentPropertyName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ArrayItemCount_k__BackingField: i32,
            pub _IsUniqueArray_k__BackingField: bool,
            pub _UniqueArrayItems_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>,
            pub _CurrentItemWriter_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Linq::JTokenWriter>,
        }
        methods {
            inst fn GetRequiredProperties(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New(tokenType: crate::Newtonsoft::Json::Linq::JTokenType, schemas: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>);
            inst fn _ctor(tokenType: crate::Newtonsoft::Json::Linq::JTokenType, schemas: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>) = ".ctor";
            inst fn get_ArrayItemCount() -> i32;
            inst fn get_CurrentItemWriter() -> __il::Gc<crate::Newtonsoft::Json::Linq::JTokenWriter>;
            inst fn get_CurrentPropertyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsUniqueArray() -> bool;
            inst fn get_RequiredProperties() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, bool>>;
            inst fn get_Schemas() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>;
            inst fn get_TokenType() -> crate::Newtonsoft::Json::Linq::JTokenType;
            inst fn get_UniqueArrayItems() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn set_ArrayItemCount(value: i32);
            inst fn set_CurrentItemWriter(value: __il::Gc<crate::Newtonsoft::Json::Linq::JTokenWriter>);
            inst fn set_CurrentPropertyName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
