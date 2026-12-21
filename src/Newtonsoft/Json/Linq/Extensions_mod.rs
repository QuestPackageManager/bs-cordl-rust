use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+Extensions")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "Extensions", feature = "Newtonsoft+Json+Linq+Extensions")]
    class Extensions: __il::Il2CppObject {
        methods {
            static fn Ancestors<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            static fn AncestorsAndSelf<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            static fn AsJEnumerable_IEnumerable_1_0(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "AsJEnumerable";
            static fn AsJEnumerable_IEnumerable_1_1<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<T>> = "AsJEnumerable";
            static fn Children_IEnumerable_1_0<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "Children";
            static fn Children_IEnumerable_1_1<T, U>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<U>> = "Children";
            static fn Convert_IEnumerable_1_0<T, U>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<U>> = "Convert";
            static fn Convert_T1<T, U>(token: T) -> U = "Convert";
            static fn Descendants<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            static fn DescendantsAndSelf<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            static fn Properties(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JObject>>>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JProperty>>>;
            static fn Value_IEnumerable_1_0<U>(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>) -> U = "Value";
            static fn Value_IEnumerable_1_1<T, U>(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> U = "Value";
            static fn Values_IEnumerable_1_1(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "Values";
            static fn Values_IEnumerable_1_3<U>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<U>> = "Values";
            static fn Values_Il2CppObject0(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "Values";
            static fn Values_Il2CppObject2<U>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<U>> = "Values";
            static fn Values_Il2CppObject4<T, U>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<U>> = "Values";
        }
    }
}
