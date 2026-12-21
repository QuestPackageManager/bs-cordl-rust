use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+JsonSchemaResolver")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "JsonSchemaResolver", feature = "Newtonsoft+Json+Schema+JsonSchemaResolver")]
    class JsonSchemaResolver: __il::Il2CppObject {
        fields {
            pub _LoadedSchemas_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>,
        }
        methods {
            virtual(4) fn GetSchema(reference: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_LoadedSchemas() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>;
            inst fn set_LoadedSchemas(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>>>);
        }
    }
}
