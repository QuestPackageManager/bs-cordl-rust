use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+StreamReader+NullStreamReader")]
cordl_type! {
    #[il2cpp("System.IO", "StreamReader/NullStreamReader", feature = "System+IO+StreamReader+NullStreamReader")]
    class StreamReader_NullStreamReader: crate::System::IO::StreamReader {
        methods {
            virtual(8) fn Dispose(disposing: bool);
            ctor fn New();
            virtual(9) fn Peek() -> i32;
            virtual(19) fn ReadBuffer() -> i32;
            virtual(14) fn ReadLine() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn ReadToEnd() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn Read_0() -> i32 = "Read";
            virtual(11) fn Read_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32 = "Read";
            inst fn _ctor() = ".ctor";
            virtual(18) fn get_BaseStream() -> __il::Gc<crate::System::IO::Stream>;
            virtual(17) fn get_CurrentEncoding() -> __il::Gc<crate::System::Text::Encoding>;
        }
    }
}
