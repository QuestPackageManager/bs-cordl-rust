use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+TextReader")]
cordl_type! {
    #[il2cpp("System.IO", "TextReader", feature = "System+IO+TextReader")]
    class TextReader: crate::System::MarshalByRefObject, contract = TextReader_Methods {
        implements {
            crate::System::IDisposable,
        }
        types {
            #[cfg(feature = "System+IO+TextReader+NullTextReader")]
            pub NullTextReader = crate::System::IO::TextReader_NullTextReader;
            #[cfg(feature = "System+IO+TextReader+SyncTextReader")]
            pub SyncTextReader = crate::System::IO::TextReader_SyncTextReader;
        }
        methods {
            virtual(7) fn Close();
            inst fn Dispose_0() = "Dispose";
            virtual(8) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New();
            virtual(9) fn Peek() -> i32;
            virtual(15) fn ReadAsync(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(16) fn ReadAsyncInternal(buffer: crate::System::Memory_1<__il::Il2CppChar>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask_1<i32>;
            virtual(14) fn ReadLine() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn ReadToEnd() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn Read_0() -> i32 = "Read";
            virtual(11) fn Read_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32 = "Read";
            virtual(12) fn Read_Span_1_2(buffer: crate::System::Span_1<__il::Il2CppChar>) -> i32 = "Read";
            static fn Synchronized(reader: __il::Gc<crate::System::IO::TextReader>) -> __il::Gc<crate::System::IO::TextReader>;
            inst fn _ctor() = ".ctor";
        }
    }
}
