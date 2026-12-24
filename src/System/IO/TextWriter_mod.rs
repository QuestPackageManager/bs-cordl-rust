use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+TextWriter")]
cordl_type! {
    #[il2cpp("System.IO", "TextWriter", feature = "System+IO+TextWriter")]
    class TextWriter: crate::System::MarshalByRefObject, contract = TextWriter_Methods {
        implements {
            crate::System::IAsyncDisposable,
            crate::System::IDisposable,
        }
        fields {
            pub CoreNewLine: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub CoreNewLineStr: __il::Gc<__il::Il2CppString>,
            pub _internalFormatProvider: __il::Gc<crate::System::IFormatProvider>,
        }
        types {
            #[cfg(feature = "System+IO+TextWriter+NullTextWriter")]
            pub NullTextWriter = crate::System::IO::TextWriter_NullTextWriter;
            #[cfg(feature = "System+IO+TextWriter+SyncTextWriter")]
            pub SyncTextWriter = crate::System::IO::TextWriter_SyncTextWriter;
        }
        methods {
            virtual(9) fn Close();
            virtual(11) fn DisposeAsync() -> crate::System::Threading::Tasks::ValueTask;
            inst fn Dispose_1() = "Dispose";
            virtual(10) fn Dispose__cordl_bool0(disposing: bool) = "Dispose";
            virtual(12) fn Flush();
            virtual(29) fn FlushAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New_0();
            ctor fn New_IFormatProvider1(formatProvider: __il::Gc<crate::System::IFormatProvider>);
            static fn Synchronized(writer: __il::Gc<crate::System::IO::TextWriter>) -> __il::Gc<crate::System::IO::TextWriter>;
            virtual(28) fn WriteAsync_Il2CppArray_i32_i32_2(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(26) fn WriteAsync_Il2CppChar0(value: __il::Il2CppChar) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(27) fn WriteAsync_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(21) fn WriteLine_0() = "WriteLine";
            virtual(22) fn WriteLine_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "WriteLine";
            virtual(23) fn WriteLine_Il2CppString2(value: __il::Gc<__il::Il2CppString>) = "WriteLine";
            virtual(24) fn WriteLine_Il2CppString_Il2CppObject3(format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>) = "WriteLine";
            virtual(25) fn WriteLine_Il2CppString_Il2CppObject_Il2CppObject_Il2CppObject4(format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>) = "WriteLine";
            virtual(17) fn Write_Il2CppArray1(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = "Write";
            virtual(18) fn Write_Il2CppArray_i32_i32_2(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "Write";
            virtual(16) fn Write_Il2CppChar0(value: __il::Il2CppChar) = "Write";
            virtual(19) fn Write_Il2CppString3(value: __il::Gc<__il::Il2CppString>) = "Write";
            virtual(20) fn Write_Il2CppString_Il2CppObject_Il2CppObject_Il2CppObject4(format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>) = "Write";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IFormatProvider1(formatProvider: __il::Gc<crate::System::IFormatProvider>) = ".ctor";
            abstract(13) fn get_Encoding() -> __il::Gc<crate::System::Text::Encoding>;
            virtual(8) fn get_FormatProvider() -> __il::Gc<crate::System::IFormatProvider>;
            virtual(14) fn get_NewLine() -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn set_NewLine(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
