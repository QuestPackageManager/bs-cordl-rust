use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+UnexceptionalStreamReader")]
cordl_type! {
    #[il2cpp("System.IO", "UnexceptionalStreamReader", feature = "System+IO+UnexceptionalStreamReader")]
    class UnexceptionalStreamReader: crate::System::IO::StreamReader {
        methods {
            inst fn CheckEOL(current: __il::Il2CppChar) -> bool;
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>);
            virtual(9) fn Peek() -> i32;
            virtual(14) fn ReadLine() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn ReadToEnd() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn Read_0() -> i32 = "Read";
            virtual(11) fn Read_Il2CppArray_i32_i32_1(dest_buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32 = "Read";
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
        }
    }
}
