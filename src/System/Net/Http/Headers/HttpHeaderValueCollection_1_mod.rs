use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+HttpHeaderValueCollection_1")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "HttpHeaderValueCollection`1", feature = "System+Net+Http+Headers+HttpHeaderValueCollection_1")]
    class HttpHeaderValueCollection_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub list: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub headers: __il::Gc<crate::System::Net::Http::Headers::HttpHeaders>,
            pub headerInfo: __il::Gc<crate::System::Net::Http::Headers::HeaderInfo>,
            pub invalidValues: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn Add(item: T);
            inst fn AddInvalidValue(invalidValue: __il::Gc<__il::Il2CppString>);
            inst fn AddRange(values: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32);
            inst fn Find(predicate: __il::Gc<crate::System::Predicate_1<T>>) -> T;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            ctor fn New(headers: __il::Gc<crate::System::Net::Http::Headers::HttpHeaders>, headerInfo: __il::Gc<crate::System::Net::Http::Headers::HeaderInfo>);
            inst fn Remove(item: T) -> bool;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(headers: __il::Gc<crate::System::Net::Http::Headers::HttpHeaders>, headerInfo: __il::Gc<crate::System::Net::Http::Headers::HeaderInfo>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_InvalidValues() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_IsReadOnly() -> bool;
        }
    }
}
