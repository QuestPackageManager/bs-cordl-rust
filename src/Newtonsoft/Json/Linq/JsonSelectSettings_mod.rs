use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonSelectSettings")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JsonSelectSettings", feature = "Newtonsoft+Json+Linq+JsonSelectSettings")]
    class JsonSelectSettings: __il::Il2CppObject {
        fields {
            pub _RegexMatchTimeout_k__BackingField: crate::System::Nullable_1<crate::System::TimeSpan>,
            pub _ErrorWhenNoMatch_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ErrorWhenNoMatch() -> bool;
            inst fn get_RegexMatchTimeout() -> crate::System::Nullable_1<crate::System::TimeSpan>;
            inst fn set_ErrorWhenNoMatch(value: bool);
            inst fn set_RegexMatchTimeout(value: crate::System::Nullable_1<crate::System::TimeSpan>);
        }
    }
}
