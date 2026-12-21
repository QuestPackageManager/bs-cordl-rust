use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpListenerPrefixCollection")]
cordl_type! {
    #[il2cpp("System.Net", "HttpListenerPrefixCollection", feature = "System+Net+HttpListenerPrefixCollection")]
    class HttpListenerPrefixCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<__il::Il2CppString>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub prefixes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub listener: __il::Gc<crate::System::Net::HttpListener>,
        }
        methods {
            inst fn Add(uriPrefix: __il::Gc<__il::Il2CppString>);
            inst fn Clear();
            inst fn Contains(uriPrefix: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, offset: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New(listener: __il::Gc<crate::System::Net::HttpListener>);
            inst fn Remove(uriPrefix: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(listener: __il::Gc<crate::System::Net::HttpListener>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
        }
    }
}
