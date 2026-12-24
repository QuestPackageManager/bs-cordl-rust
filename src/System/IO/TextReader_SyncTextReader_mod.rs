use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+TextReader+SyncTextReader")]
cordl_type! {
    #[il2cpp("System.IO", "TextReader/SyncTextReader", feature = "System+IO+TextReader+SyncTextReader")]
    class TextReader_SyncTextReader: crate::System::IO::TextReader {
        fields {
            pub _in: __il::Gc<crate::System::IO::TextReader>,
        }
        methods {
            virtual(7) fn Close();
            virtual(8) fn Dispose(disposing: bool);
            ctor fn New(t: __il::Gc<crate::System::IO::TextReader>);
            virtual(9) fn Peek() -> i32;
            virtual(15) fn ReadAsync(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(14) fn ReadLine() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn ReadToEnd() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn Read_0() -> i32 = "Read";
            virtual(11) fn Read_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32 = "Read";
            inst fn _ctor(t: __il::Gc<crate::System::IO::TextReader>) = ".ctor";
        }
    }
}
