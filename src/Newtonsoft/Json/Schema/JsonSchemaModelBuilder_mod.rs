use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+JsonSchemaModelBuilder")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "JsonSchemaModelBuilder", feature = "Newtonsoft+Json+Schema+JsonSchemaModelBuilder")]
    class JsonSchemaModelBuilder: __il::Il2CppObject {
        fields {
            pub _nodes: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNodeCollection>,
            pub _nodeModels: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>>>,
            pub _node: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>,
        }
        methods {
            inst fn AddAdditionalItems(parentNode: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            inst fn AddAdditionalProperties(parentNode: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            inst fn AddItem(parentNode: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>, index: i32, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            inst fn AddProperties(source: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>, target: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>>>);
            inst fn AddProperty(target: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>>>, propertyName: __il::Gc<__il::Il2CppString>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>);
            inst fn AddSchema(existingNode: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>;
            inst fn Build(schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>;
            inst fn BuildNodeModel(node: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaModel>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
