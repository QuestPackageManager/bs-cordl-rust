use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonConstructorAttribute")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonConstructorAttribute", feature = "Newtonsoft+Json+JsonConstructorAttribute")]
    class JsonConstructorAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
