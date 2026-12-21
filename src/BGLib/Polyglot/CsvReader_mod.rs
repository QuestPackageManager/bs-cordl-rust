use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+CsvReader")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "CsvReader", feature = "BGLib+Polyglot+CsvReader")]
    class CsvReader: __il::Il2CppObject {
        types {
            #[cfg(feature = "BGLib+Polyglot+CsvReader+ParsingMode")]
            pub ParsingMode = crate::BGLib::Polyglot::CsvReader_ParsingMode;
        }
        methods {
            ctor fn New();
            static fn Parse(src: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+Polyglot+CsvReader+ParsingMode")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "CsvReader/ParsingMode")]
    enum CsvReader_ParsingMode: i32 {
        InQuote = 2i32,
        None = 0i32,
        OutQuote = 1i32,
    }
}
