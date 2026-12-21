use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+ValidationEventArgs")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "ValidationEventArgs", feature = "Newtonsoft+Json+Schema+ValidationEventArgs")]
    class ValidationEventArgs: crate::System::EventArgs {
        fields {
            pub _ex: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaException>,
        }
        methods {
            ctor fn New(ex: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaException>);
            inst fn _ctor(ex: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaException>) = ".ctor";
            inst fn get_Exception() -> __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchemaException>;
            inst fn get_Message() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Path() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
