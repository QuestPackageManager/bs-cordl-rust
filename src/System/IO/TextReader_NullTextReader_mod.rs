use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+TextReader+NullTextReader")]
cordl_type! {
    #[il2cpp("System.IO", "TextReader/NullTextReader", feature = "System+IO+TextReader+NullTextReader")]
    class TextReader_NullTextReader: crate::System::IO::TextReader {
        methods {
            ctor fn New();
            virtual(11) fn Read(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32;
            virtual(14) fn ReadLine() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
