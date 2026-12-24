use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+UnexceptionalStreamWriter")]
cordl_type! {
    #[il2cpp("System.IO", "UnexceptionalStreamWriter", feature = "System+IO+UnexceptionalStreamWriter")]
    class UnexceptionalStreamWriter: crate::System::IO::StreamWriter {
        methods {
            virtual(12) fn Flush();
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>);
            virtual(17) fn Write_Il2CppArray2(value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = "Write";
            virtual(18) fn Write_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "Write";
            virtual(16) fn Write_Il2CppChar1(value: __il::Il2CppChar) = "Write";
            virtual(19) fn Write_Il2CppString3(value: __il::Gc<__il::Il2CppString>) = "Write";
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
        }
    }
}
