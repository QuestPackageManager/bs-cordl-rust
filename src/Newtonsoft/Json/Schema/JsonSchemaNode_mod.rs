use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+JsonSchemaNode")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "JsonSchemaNode", feature = "Newtonsoft+Json+Schema+JsonSchemaNode")]
    class JsonSchemaNode: __il::Il2CppObject {
        fields {
            pub _Id_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Schemas_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>,
            pub _Properties_k__BackingField: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>>>,
            pub _PatternProperties_k__BackingField: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>>>,
            pub _Items_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>>>,
            pub _AdditionalProperties_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>,
            pub _AdditionalItems_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>,
        }
        methods {
            inst fn Combine(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>;
            static fn GetId(schemata: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_JsonSchema0(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            ctor fn New_JsonSchemaNode_JsonSchema1(source: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            inst fn _ctor_JsonSchema0(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>) = ".ctor";
            inst fn _ctor_JsonSchemaNode_JsonSchema1(source: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>) = ".ctor";
            inst fn get_AdditionalItems() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>;
            inst fn get_AdditionalProperties() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>;
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>>>;
            inst fn get_PatternProperties() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>>>;
            inst fn get_Properties() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>>>;
            inst fn get_Schemas() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>;
            inst fn set_AdditionalItems(value: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>);
            inst fn set_AdditionalProperties(value: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>);
        }
    }
}
