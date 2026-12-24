use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+StringReader")]
cordl_type! {
    #[il2cpp("System.IO", "StringReader", feature = "System+IO+StringReader")]
    class StringReader: crate::System::IO::TextReader {
        fields {
            pub _s: __il::Gc<__il::Il2CppString>,
            pub _pos: i32,
            pub _length: i32,
        }
        methods {
            virtual(7) fn Close();
            virtual(8) fn Dispose(disposing: bool);
            ctor fn New(s: __il::Gc<__il::Il2CppString>);
            virtual(9) fn Peek() -> i32;
            virtual(15) fn ReadAsync(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(14) fn ReadLine() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn ReadToEnd() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn Read_0() -> i32 = "Read";
            virtual(11) fn Read_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32 = "Read";
            inst fn _ctor(s: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
