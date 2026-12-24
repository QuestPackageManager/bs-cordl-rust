use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+TextWriter+NullTextWriter")]
cordl_type! {
    #[il2cpp("System.IO", "TextWriter/NullTextWriter", feature = "System+IO+TextWriter+NullTextWriter")]
    class TextWriter_NullTextWriter: crate::System::IO::TextWriter {
        methods {
            ctor fn New();
            virtual(21) fn WriteLine_0() = "WriteLine";
            virtual(23) fn WriteLine_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "WriteLine";
            virtual(18) fn Write_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "Write";
            virtual(16) fn Write_Il2CppChar2(value: __il::Il2CppChar) = "Write";
            virtual(19) fn Write_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "Write";
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_Encoding() -> __il::Gc<crate::System::Text::Encoding>;
        }
    }
}
