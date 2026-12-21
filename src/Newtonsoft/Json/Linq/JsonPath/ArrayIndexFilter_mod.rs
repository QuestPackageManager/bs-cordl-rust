use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+ArrayIndexFilter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "ArrayIndexFilter", feature = "Newtonsoft+Json+Linq+JsonPath+ArrayIndexFilter")]
    class ArrayIndexFilter: crate::Newtonsoft::Json::Linq::JsonPath::PathFilter {
        fields {
            pub _Index_k__BackingField: crate::System::Nullable_1<i32>,
        }
        methods {
            virtual(4) fn ExecuteFilter(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, current: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Index() -> crate::System::Nullable_1<i32>;
            inst fn set_Index(value: crate::System::Nullable_1<i32>);
        }
    }
}
