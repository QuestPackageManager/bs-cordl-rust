use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+JsonSchemaModel")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "JsonSchemaModel", feature = "Newtonsoft+Json+Schema+JsonSchemaModel")]
    class JsonSchemaModel: __il::Il2CppObject {
        fields {
            pub _Required_k__BackingField: bool,
            pub _Type_k__BackingField: crate::Newtonsoft::Json::Schema::JsonSchemaType,
            pub _MinimumLength_k__BackingField: crate::System::Nullable_1<i32>,
            pub _MaximumLength_k__BackingField: crate::System::Nullable_1<i32>,
            pub _DivisibleBy_k__BackingField: crate::System::Nullable_1<f64>,
            pub _Minimum_k__BackingField: crate::System::Nullable_1<f64>,
            pub _Maximum_k__BackingField: crate::System::Nullable_1<f64>,
            pub _ExclusiveMinimum_k__BackingField: bool,
            pub _ExclusiveMaximum_k__BackingField: bool,
            pub _MinimumItems_k__BackingField: crate::System::Nullable_1<i32>,
            pub _MaximumItems_k__BackingField: crate::System::Nullable_1<i32>,
            pub _Patterns_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppString>>>,
            pub _Items_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>,
            pub _Properties_k__BackingField: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>,
            pub _PatternProperties_k__BackingField: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>,
            pub _AdditionalProperties_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>,
            pub _AdditionalItems_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>,
            pub _PositionalItemsValidation_k__BackingField: bool,
            pub _AllowAdditionalProperties_k__BackingField: bool,
            pub _AllowAdditionalItems_k__BackingField: bool,
            pub _UniqueItems_k__BackingField: bool,
            pub _Enum_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>,
            pub _Disallow_k__BackingField: crate::Newtonsoft::Json::Schema::JsonSchemaType,
        }
        methods {
            static fn Combine(model: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            static fn Create(schemata: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_AdditionalItems() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>;
            inst fn get_AdditionalProperties() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>;
            inst fn get_AllowAdditionalItems() -> bool;
            inst fn get_AllowAdditionalProperties() -> bool;
            inst fn get_Disallow() -> crate::Newtonsoft::Json::Schema::JsonSchemaType;
            inst fn get_DivisibleBy() -> crate::System::Nullable_1<f64>;
            inst fn get_Enum() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn get_ExclusiveMaximum() -> bool;
            inst fn get_ExclusiveMinimum() -> bool;
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>;
            inst fn get_Maximum() -> crate::System::Nullable_1<f64>;
            inst fn get_MaximumItems() -> crate::System::Nullable_1<i32>;
            inst fn get_MaximumLength() -> crate::System::Nullable_1<i32>;
            inst fn get_Minimum() -> crate::System::Nullable_1<f64>;
            inst fn get_MinimumItems() -> crate::System::Nullable_1<i32>;
            inst fn get_MinimumLength() -> crate::System::Nullable_1<i32>;
            inst fn get_PatternProperties() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>;
            inst fn get_Patterns() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_PositionalItemsValidation() -> bool;
            inst fn get_Properties() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>;
            inst fn get_Required() -> bool;
            inst fn get_Type() -> crate::Newtonsoft::Json::Schema::JsonSchemaType;
            inst fn get_UniqueItems() -> bool;
            inst fn set_AdditionalItems(value: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>);
            inst fn set_AdditionalProperties(value: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>);
            inst fn set_AllowAdditionalItems(value: bool);
            inst fn set_AllowAdditionalProperties(value: bool);
            inst fn set_Disallow(value: crate::Newtonsoft::Json::Schema::JsonSchemaType);
            inst fn set_DivisibleBy(value: crate::System::Nullable_1<f64>);
            inst fn set_Enum(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>);
            inst fn set_ExclusiveMaximum(value: bool);
            inst fn set_ExclusiveMinimum(value: bool);
            inst fn set_Items(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>);
            inst fn set_Maximum(value: crate::System::Nullable_1<f64>);
            inst fn set_MaximumItems(value: crate::System::Nullable_1<i32>);
            inst fn set_MaximumLength(value: crate::System::Nullable_1<i32>);
            inst fn set_Minimum(value: crate::System::Nullable_1<f64>);
            inst fn set_MinimumItems(value: crate::System::Nullable_1<i32>);
            inst fn set_MinimumLength(value: crate::System::Nullable_1<i32>);
            inst fn set_PatternProperties(value: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>);
            inst fn set_Patterns(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppString>>>);
            inst fn set_PositionalItemsValidation(value: bool);
            inst fn set_Properties(value: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>);
            inst fn set_Required(value: bool);
            inst fn set_Type(value: crate::Newtonsoft::Json::Schema::JsonSchemaType);
            inst fn set_UniqueItems(value: bool);
        }
    }
}
