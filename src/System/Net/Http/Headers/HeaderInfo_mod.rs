use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+HeaderInfo")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "HeaderInfo", feature = "System+Net+Http+Headers+HeaderInfo")]
    class HeaderInfo: __il::Il2CppObject, contract = HeaderInfo_Methods {
        fields {
            pub AllowsMany: bool,
            pub HeaderKind: crate::System::Net::Http::Headers::HttpHeaderKind,
            pub Name: __il::Gc<__il::Il2CppString>,
            pub _CustomToString_k__BackingField: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppString>>>,
        }
        types {
            #[cfg(feature = "System+Net+Http+Headers+HeaderInfo+CollectionHeaderTypeInfo_2")]
            pub CollectionHeaderTypeInfo_2<T, U> = crate::System::Net::Http::Headers::HeaderInfo_CollectionHeaderTypeInfo_2<T, U>;
            #[cfg(feature = "System+Net+Http+Headers+HeaderInfo+HeaderTypeInfo_2")]
            pub HeaderTypeInfo_2<T, U> = crate::System::Net::Http::Headers::HeaderInfo_HeaderTypeInfo_2<T, U>;
        }
        methods {
            abstract(5) fn AddToCollection(collection: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            abstract(6) fn CreateCollection_HeaderInfo1(headers: __il::Gc<crate::System::Net::Http::Headers::HttpHeaders>, headerInfo: __il::Gc<crate::System::Net::Http::Headers::HeaderInfo>) -> __il::Gc<__il::Il2CppObject> = "CreateCollection";
            inst fn CreateCollection_HttpHeaders0(headers: __il::Gc<crate::System::Net::Http::Headers::HttpHeaders>) -> __il::Gc<__il::Il2CppObject> = "CreateCollection";
            static fn CreateMulti<T>(name: __il::Gc<__il::Il2CppString>, elementParser: __il::Gc<crate::System::Net::Http::Headers::TryParseListDelegate_1<T>>, headerKind: crate::System::Net::Http::Headers::HttpHeaderKind, minimalCount: i32, separator: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::Http::Headers::HeaderInfo>;
            static fn CreateSingle<T>(name: __il::Gc<__il::Il2CppString>, parser: __il::Gc<crate::System::Net::Http::Headers::TryParseDelegate_1<T>>, headerKind: crate::System::Net::Http::Headers::HttpHeaderKind, toString: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Net::Http::Headers::HeaderInfo>;
            ctor fn New(name: __il::Gc<__il::Il2CppString>, headerKind: crate::System::Net::Http::Headers::HttpHeaderKind);
            abstract(7) fn ToStringCollection(collection: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            abstract(8) fn TryParse(value: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, headerKind: crate::System::Net::Http::Headers::HttpHeaderKind) = ".ctor";
            inst fn get_CustomToString() -> __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppString>>>;
            virtual(4) fn get_Separator() -> __il::Gc<__il::Il2CppString>;
            inst fn set_CustomToString(value: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppString>>>);
        }
    }
}
