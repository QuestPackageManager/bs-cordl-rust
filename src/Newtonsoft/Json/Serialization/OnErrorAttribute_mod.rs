use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+OnErrorAttribute")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "OnErrorAttribute", feature = "Newtonsoft+Json+Serialization+OnErrorAttribute")]
    class OnErrorAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
