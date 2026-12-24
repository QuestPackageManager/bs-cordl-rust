use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+CStreamReader")]
cordl_type! {
    #[il2cpp("System.IO", "CStreamReader", feature = "System+IO+CStreamReader")]
    class CStreamReader: crate::System::IO::StreamReader {
        fields {
            pub driver: __il::Gc<crate::System::TermInfoDriver>,
        }
        methods {
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>);
            virtual(9) fn Peek() -> i32;
            virtual(14) fn ReadLine() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn ReadToEnd() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn Read_0() -> i32 = "Read";
            virtual(11) fn Read_Il2CppArray_i32_i32_1(dest: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32 = "Read";
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
        }
    }
}
