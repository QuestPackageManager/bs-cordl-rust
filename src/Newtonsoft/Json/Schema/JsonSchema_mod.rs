use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+JsonSchema")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "JsonSchema", feature = "Newtonsoft+Json+Schema+JsonSchema")]
    class JsonSchema: __il::Il2CppObject {
        fields {
            pub _Id_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Title_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Required_k__BackingField: crate::System::Nullable_1<bool>,
            pub _ReadOnly_k__BackingField: crate::System::Nullable_1<bool>,
            pub _Hidden_k__BackingField: crate::System::Nullable_1<bool>,
            pub _Transient_k__BackingField: crate::System::Nullable_1<bool>,
            pub _Description_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Type_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::Schema::JsonSchemaType>,
            pub _Pattern_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _MinimumLength_k__BackingField: crate::System::Nullable_1<i32>,
            pub _MaximumLength_k__BackingField: crate::System::Nullable_1<i32>,
            pub _DivisibleBy_k__BackingField: crate::System::Nullable_1<f64>,
            pub _Minimum_k__BackingField: crate::System::Nullable_1<f64>,
            pub _Maximum_k__BackingField: crate::System::Nullable_1<f64>,
            pub _ExclusiveMinimum_k__BackingField: crate::System::Nullable_1<bool>,
            pub _ExclusiveMaximum_k__BackingField: crate::System::Nullable_1<bool>,
            pub _MinimumItems_k__BackingField: crate::System::Nullable_1<i32>,
            pub _MaximumItems_k__BackingField: crate::System::Nullable_1<i32>,
            pub _Items_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>,
            pub _PositionalItemsValidation_k__BackingField: bool,
            pub _AdditionalItems_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>,
            pub _AllowAdditionalItems_k__BackingField: bool,
            pub _UniqueItems_k__BackingField: bool,
            pub _Properties_k__BackingField: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>,
            pub _AdditionalProperties_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>,
            pub _PatternProperties_k__BackingField: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>,
            pub _AllowAdditionalProperties_k__BackingField: bool,
            pub _Requires_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Enum_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>,
            pub _Disallow_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::Schema::JsonSchemaType>,
            pub _Default_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>,
            pub _Extends_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>,
            pub _Format_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Location_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _internalId: __il::Gc<__il::Il2CppString>,
            pub _DeferredReference_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ReferencesResolved_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            static fn Parse_Il2CppString0(json: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema> = "Parse";
            static fn Parse_JsonSchemaResolver1(json: __il::Gc<__il::Il2CppString>, resolver: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaResolver>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema> = "Parse";
            static fn Read_JsonReader0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema> = "Read";
            static fn Read_JsonSchemaResolver1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, resolver: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaResolver>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema> = "Read";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn WriteTo_JsonSchemaResolver1(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, resolver: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaResolver>) = "WriteTo";
            inst fn WriteTo_JsonWriter0(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>) = "WriteTo";
            inst fn _ctor() = ".ctor";
            inst fn get_AdditionalItems() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>;
            inst fn get_AdditionalProperties() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>;
            inst fn get_AllowAdditionalItems() -> bool;
            inst fn get_AllowAdditionalProperties() -> bool;
            inst fn get_Default() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn get_DeferredReference() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Description() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Disallow() -> crate::System::Nullable_1<crate::Newtonsoft::Json::Schema::JsonSchemaType>;
            inst fn get_DivisibleBy() -> crate::System::Nullable_1<f64>;
            inst fn get_Enum() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn get_ExclusiveMaximum() -> crate::System::Nullable_1<bool>;
            inst fn get_ExclusiveMinimum() -> crate::System::Nullable_1<bool>;
            inst fn get_Extends() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>;
            inst fn get_Format() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Hidden() -> crate::System::Nullable_1<bool>;
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_InternalId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>;
            inst fn get_Location() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Maximum() -> crate::System::Nullable_1<f64>;
            inst fn get_MaximumItems() -> crate::System::Nullable_1<i32>;
            inst fn get_MaximumLength() -> crate::System::Nullable_1<i32>;
            inst fn get_Minimum() -> crate::System::Nullable_1<f64>;
            inst fn get_MinimumItems() -> crate::System::Nullable_1<i32>;
            inst fn get_MinimumLength() -> crate::System::Nullable_1<i32>;
            inst fn get_Pattern() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PatternProperties() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>;
            inst fn get_PositionalItemsValidation() -> bool;
            inst fn get_Properties() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>;
            inst fn get_ReadOnly() -> crate::System::Nullable_1<bool>;
            inst fn get_ReferencesResolved() -> bool;
            inst fn get_Required() -> crate::System::Nullable_1<bool>;
            inst fn get_Requires() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Title() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Transient() -> crate::System::Nullable_1<bool>;
            inst fn get_Type() -> crate::System::Nullable_1<crate::Newtonsoft::Json::Schema::JsonSchemaType>;
            inst fn get_UniqueItems() -> bool;
            inst fn set_AdditionalItems(value: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            inst fn set_AdditionalProperties(value: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            inst fn set_AllowAdditionalItems(value: bool);
            inst fn set_AllowAdditionalProperties(value: bool);
            inst fn set_Default(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn set_DeferredReference(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Description(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Disallow(value: crate::System::Nullable_1<crate::Newtonsoft::Json::Schema::JsonSchemaType>);
            inst fn set_DivisibleBy(value: crate::System::Nullable_1<f64>);
            inst fn set_Enum(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>);
            inst fn set_ExclusiveMaximum(value: crate::System::Nullable_1<bool>);
            inst fn set_ExclusiveMinimum(value: crate::System::Nullable_1<bool>);
            inst fn set_Extends(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>);
            inst fn set_Format(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Hidden(value: crate::System::Nullable_1<bool>);
            inst fn set_Id(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Items(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>);
            inst fn set_Location(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Maximum(value: crate::System::Nullable_1<f64>);
            inst fn set_MaximumItems(value: crate::System::Nullable_1<i32>);
            inst fn set_MaximumLength(value: crate::System::Nullable_1<i32>);
            inst fn set_Minimum(value: crate::System::Nullable_1<f64>);
            inst fn set_MinimumItems(value: crate::System::Nullable_1<i32>);
            inst fn set_MinimumLength(value: crate::System::Nullable_1<i32>);
            inst fn set_Pattern(value: __il::Gc<__il::Il2CppString>);
            inst fn set_PatternProperties(value: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>);
            inst fn set_PositionalItemsValidation(value: bool);
            inst fn set_Properties(value: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>);
            inst fn set_ReadOnly(value: crate::System::Nullable_1<bool>);
            inst fn set_ReferencesResolved(value: bool);
            inst fn set_Required(value: crate::System::Nullable_1<bool>);
            inst fn set_Requires(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Title(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Transient(value: crate::System::Nullable_1<bool>);
            inst fn set_Type(value: crate::System::Nullable_1<crate::Newtonsoft::Json::Schema::JsonSchemaType>);
            inst fn set_UniqueItems(value: bool);
        }
    }
}
