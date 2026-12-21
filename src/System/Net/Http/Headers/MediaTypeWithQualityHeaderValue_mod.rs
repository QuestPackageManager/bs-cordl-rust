use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+MediaTypeWithQualityHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "MediaTypeWithQualityHeaderValue", feature = "System+Net+Http+Headers+MediaTypeWithQualityHeaderValue")]
    class MediaTypeWithQualityHeaderValue: crate::System::Net::Http::Headers::MediaTypeHeaderValue {
        methods {
            ctor fn New_1();
            ctor fn New_Il2CppString0(mediaType: __il::Gc<__il::Il2CppString>);
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::MediaTypeWithQualityHeaderValue>>>>) -> bool;
            static fn TryParseElement(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::MediaTypeWithQualityHeaderValue>>, t: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString0(mediaType: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
