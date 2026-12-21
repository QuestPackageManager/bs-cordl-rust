use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+ArrayMultipleIndexFilter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "ArrayMultipleIndexFilter", feature = "Newtonsoft+Json+Linq+JsonPath+ArrayMultipleIndexFilter")]
    class ArrayMultipleIndexFilter: crate::Newtonsoft::Json::Linq::JsonPath::PathFilter {
        fields {
            pub Indexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
        }
        methods {
            virtual(4) fn ExecuteFilter(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, current: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            ctor fn New(indexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn _ctor(indexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = ".ctor";
        }
    }
}
