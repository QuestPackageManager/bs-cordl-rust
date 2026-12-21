use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+CollectionParser")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "CollectionParser", feature = "System+Net+Http+Headers+CollectionParser")]
    class CollectionParser: __il::Il2CppObject {
        methods {
            static fn TryParseStringElement(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, t: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            static fn TryParse_ByRefMut1(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>) -> bool = "TryParse";
            static fn TryParse_ElementTryParser_1_ByRefMut0<T>(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, parser: __il::Gc<crate::System::Net::Http::Headers::ElementTryParser_1<T>>, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<T>>>) -> bool = "TryParse";
        }
    }
}
