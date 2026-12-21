use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JTokenEqualityComparer")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JTokenEqualityComparer", feature = "Newtonsoft+Json+Linq+JTokenEqualityComparer")]
    class JTokenEqualityComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
        }
        methods {
            inst fn Equals(x: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, y: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            inst fn GetHashCode(obj: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
