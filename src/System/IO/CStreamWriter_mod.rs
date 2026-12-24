use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+CStreamWriter")]
cordl_type! {
    #[il2cpp("System.IO", "CStreamWriter", feature = "System+IO+CStreamWriter")]
    class CStreamWriter: crate::System::IO::StreamWriter {
        fields {
            pub driver: __il::Gc<crate::System::TermInfoDriver>,
        }
        methods {
            inst fn InternalWriteChar(val: __il::Il2CppChar);
            inst fn InternalWriteChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, n: i32);
            inst fn InternalWriteString(val: __il::Gc<__il::Il2CppString>);
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, leaveOpen: bool);
            virtual(23) fn WriteLine(val: __il::Gc<__il::Il2CppString>);
            virtual(17) fn Write_Il2CppArray2(val: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = "Write";
            virtual(18) fn Write_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "Write";
            virtual(16) fn Write_Il2CppChar1(val: __il::Il2CppChar) = "Write";
            virtual(19) fn Write_Il2CppString3(val: __il::Gc<__il::Il2CppString>) = "Write";
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, leaveOpen: bool) = ".ctor";
        }
    }
}
