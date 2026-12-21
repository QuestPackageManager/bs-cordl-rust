use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+IJEnumerable_1")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "IJEnumerable`1", feature = "Newtonsoft+Json+Linq+IJEnumerable_1")]
    interface IJEnumerable_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(0) fn get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
        }
    }
}
