use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+ErrorEventArgs")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "ErrorEventArgs", feature = "Newtonsoft+Json+Serialization+ErrorEventArgs")]
    class ErrorEventArgs: crate::System::EventArgs {
        fields {
            pub _CurrentObject_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _ErrorContext_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::ErrorContext>,
        }
        methods {
            ctor fn New(currentObject: __il::Gc<__il::Il2CppObject>, errorContext: __il::Gc<crate::Newtonsoft::Json::Serialization::ErrorContext>);
            inst fn _ctor(currentObject: __il::Gc<__il::Il2CppObject>, errorContext: __il::Gc<crate::Newtonsoft::Json::Serialization::ErrorContext>) = ".ctor";
            inst fn get_CurrentObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_ErrorContext() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ErrorContext>;
        }
    }
}
