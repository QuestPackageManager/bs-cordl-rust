use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+CamelCasePropertyNamesContractResolver")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "CamelCasePropertyNamesContractResolver", feature = "Newtonsoft+Json+Serialization+CamelCasePropertyNamesContractResolver")]
    class CamelCasePropertyNamesContractResolver: crate::Newtonsoft::Json::Serialization::DefaultContractResolver {
        methods {
            virtual(20) fn GetNameTable() -> __il::Gc<crate::Newtonsoft::Json::DefaultJsonNameTable>;
            ctor fn New();
            virtual(5) fn ResolveContract(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>;
            inst fn _ctor() = ".ctor";
        }
    }
}
