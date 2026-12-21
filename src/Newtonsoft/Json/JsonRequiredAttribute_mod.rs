use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonRequiredAttribute")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonRequiredAttribute", feature = "Newtonsoft+Json+JsonRequiredAttribute")]
    class JsonRequiredAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
