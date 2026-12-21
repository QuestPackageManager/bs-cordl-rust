use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonContractType")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonContractType")]
    enum JsonContractType: i32 {
        Array = 2i32,
        Dictionary = 5i32,
        Dynamic = 6i32,
        Linq = 8i32,
        None = 0i32,
        Object = 1i32,
        Primitive = 3i32,
        Serializable = 7i32,
        String = 4i32,
    }
}
