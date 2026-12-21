use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonIgnoreAttribute")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonIgnoreAttribute", feature = "Newtonsoft+Json+JsonIgnoreAttribute")]
    class JsonIgnoreAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
