use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+HeaderInfo+CollectionHeaderTypeInfo_2")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "HeaderInfo/CollectionHeaderTypeInfo`2", feature = "System+Net+Http+Headers+HeaderInfo+CollectionHeaderTypeInfo_2")]
    class HeaderInfo_CollectionHeaderTypeInfo_2<T, U>: crate::System::Net::Http::Headers::HeaderInfo_HeaderTypeInfo_2<T, U> {
        fields {
            pub minimalCount: i32,
            pub separator: __il::Gc<__il::Il2CppString>,
            pub parser: __il::Gc<crate::System::Net::Http::Headers::TryParseListDelegate_1<T>>,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, parser: __il::Gc<crate::System::Net::Http::Headers::TryParseListDelegate_1<T>>, headerKind: crate::System::Net::Http::Headers::HttpHeaderKind, minimalCount: i32, separator: __il::Gc<__il::Il2CppString>);
            virtual(8) fn TryParse(value: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, parser: __il::Gc<crate::System::Net::Http::Headers::TryParseListDelegate_1<T>>, headerKind: crate::System::Net::Http::Headers::HttpHeaderKind, minimalCount: i32, separator: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(4) fn get_Separator() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
