use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JEnumerable_1")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JEnumerable`1", feature = "Newtonsoft+Json+Linq+JEnumerable_1")]
    struct JEnumerable_1<T> {
        implements {
            crate::Newtonsoft::Json::Linq::IJEnumerable_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
            crate::System::IEquatable_1<crate::Newtonsoft::Json::Linq::JEnumerable_1<T>>,
        }
        fields {
            pub _enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_JEnumerable_1_0(other: crate::Newtonsoft::Json::Linq::JEnumerable_1<T>) -> bool = "Equals";
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) = ".ctor";
            inst fn get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
        }
    }
}
