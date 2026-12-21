use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonMergeSettings")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JsonMergeSettings", feature = "Newtonsoft+Json+Linq+JsonMergeSettings")]
    class JsonMergeSettings: __il::Il2CppObject {
        fields {
            pub _mergeArrayHandling: crate::Newtonsoft::Json::Linq::MergeArrayHandling,
            pub _mergeNullValueHandling: crate::Newtonsoft::Json::Linq::MergeNullValueHandling,
            pub _propertyNameComparison: crate::System::StringComparison,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_MergeArrayHandling() -> crate::Newtonsoft::Json::Linq::MergeArrayHandling;
            inst fn get_MergeNullValueHandling() -> crate::Newtonsoft::Json::Linq::MergeNullValueHandling;
            inst fn get_PropertyNameComparison() -> crate::System::StringComparison;
            inst fn set_MergeArrayHandling(value: crate::Newtonsoft::Json::Linq::MergeArrayHandling);
            inst fn set_MergeNullValueHandling(value: crate::Newtonsoft::Json::Linq::MergeNullValueHandling);
            inst fn set_PropertyNameComparison(value: crate::System::StringComparison);
        }
    }
}
