use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+StringWriter")]
cordl_type! {
    #[il2cpp("System.IO", "StringWriter", feature = "System+IO+StringWriter")]
    class StringWriter: crate::System::IO::TextWriter {
        fields {
            pub _sb: __il::Gc<crate::System::Text::StringBuilder>,
            pub _isOpen: bool,
        }
        methods {
            virtual(9) fn Close();
            virtual(10) fn Dispose(disposing: bool);
            virtual(29) fn FlushAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New_0();
            ctor fn New_IFormatProvider1(formatProvider: __il::Gc<crate::System::IFormatProvider>);
            ctor fn New_StringBuilder2(sb: __il::Gc<crate::System::Text::StringBuilder>);
            ctor fn New_StringBuilder_IFormatProvider3(sb: __il::Gc<crate::System::Text::StringBuilder>, formatProvider: __il::Gc<crate::System::IFormatProvider>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(28) fn WriteAsync_Il2CppArray_i32_i32_2(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(26) fn WriteAsync_Il2CppChar0(value: __il::Il2CppChar) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(27) fn WriteAsync_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(18) fn Write_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "Write";
            virtual(16) fn Write_Il2CppChar0(value: __il::Il2CppChar) = "Write";
            virtual(19) fn Write_Il2CppString2(value: __il::Gc<__il::Il2CppString>) = "Write";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IFormatProvider1(formatProvider: __il::Gc<crate::System::IFormatProvider>) = ".ctor";
            inst fn _ctor_StringBuilder2(sb: __il::Gc<crate::System::Text::StringBuilder>) = ".ctor";
            inst fn _ctor_StringBuilder_IFormatProvider3(sb: __il::Gc<crate::System::Text::StringBuilder>, formatProvider: __il::Gc<crate::System::IFormatProvider>) = ".ctor";
            virtual(13) fn get_Encoding() -> __il::Gc<crate::System::Text::Encoding>;
        }
    }
}
