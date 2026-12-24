use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+IContractResolver")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "IContractResolver", feature = "Newtonsoft+Json+Serialization+IContractResolver")]
    interface IContractResolver, contract = IContractResolver_Methods {
        methods {
            virtual(0) fn ResolveContract(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>;
        }
    }
}
