use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+ArraySliceFilter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "ArraySliceFilter", feature = "Newtonsoft+Json+Linq+JsonPath+ArraySliceFilter")]
    class ArraySliceFilter: crate::Newtonsoft::Json::Linq::JsonPath::PathFilter {
        fields {
            pub _Start_k__BackingField: crate::System::Nullable_1<i32>,
            pub _End_k__BackingField: crate::System::Nullable_1<i32>,
            pub _Step_k__BackingField: crate::System::Nullable_1<i32>,
        }
        methods {
            virtual(4) fn ExecuteFilter(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, current: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn IsValid(index: i32, stopIndex: i32, positiveStep: bool) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_End() -> crate::System::Nullable_1<i32>;
            inst fn get_Start() -> crate::System::Nullable_1<i32>;
            inst fn get_Step() -> crate::System::Nullable_1<i32>;
            inst fn set_End(value: crate::System::Nullable_1<i32>);
            inst fn set_Start(value: crate::System::Nullable_1<i32>);
            inst fn set_Step(value: crate::System::Nullable_1<i32>);
        }
    }
}
