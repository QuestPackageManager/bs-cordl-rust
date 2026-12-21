use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+JsonSchemaNodeCollection")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "JsonSchemaNodeCollection", feature = "Newtonsoft+Json+Schema+JsonSchemaNodeCollection")]
    class JsonSchemaNodeCollection: crate::System::Collections::ObjectModel::KeyedCollection_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>> {
        methods {
            virtual(39) fn GetKeyForItem(item: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaNode>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
