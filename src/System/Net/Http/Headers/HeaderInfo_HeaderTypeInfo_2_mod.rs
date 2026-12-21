use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+HeaderInfo+HeaderTypeInfo_2")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "HeaderInfo/HeaderTypeInfo`2", feature = "System+Net+Http+Headers+HeaderInfo+HeaderTypeInfo_2")]
    class HeaderInfo_HeaderTypeInfo_2<T, U>: crate::System::Net::Http::Headers::HeaderInfo {
        fields {
            pub parser: __il::Gc<crate::System::Net::Http::Headers::TryParseDelegate_1<T>>,
        }
        methods {
            virtual(5) fn AddToCollection(collection: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(6) fn CreateCollection(headers: __il::Gc<crate::System::Net::Http::Headers::HttpHeaders>, headerInfo: __il::Gc<crate::System::Net::Http::Headers::HeaderInfo>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(name: __il::Gc<__il::Il2CppString>, parser: __il::Gc<crate::System::Net::Http::Headers::TryParseDelegate_1<T>>, headerKind: crate::System::Net::Http::Headers::HttpHeaderKind);
            virtual(7) fn ToStringCollection(collection: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            virtual(8) fn TryParse(value: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, parser: __il::Gc<crate::System::Net::Http::Headers::TryParseDelegate_1<T>>, headerKind: crate::System::Net::Http::Headers::HttpHeaderKind) = ".ctor";
        }
    }
}
