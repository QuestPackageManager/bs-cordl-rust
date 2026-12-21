use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+TransferCodingWithQualityHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "TransferCodingWithQualityHeaderValue", feature = "System+Net+Http+Headers+TransferCodingWithQualityHeaderValue")]
    class TransferCodingWithQualityHeaderValue: crate::System::Net::Http::Headers::TransferCodingHeaderValue {
        methods {
            ctor fn New();
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::TransferCodingWithQualityHeaderValue>>>>) -> bool;
            static fn TryParseElement(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::TransferCodingWithQualityHeaderValue>>, t: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
