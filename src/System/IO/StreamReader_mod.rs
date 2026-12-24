use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+StreamReader")]
cordl_type! {
    #[il2cpp("System.IO", "StreamReader", feature = "System+IO+StreamReader")]
    class StreamReader: crate::System::IO::TextReader {
        fields {
            pub _stream: __il::Gc<crate::System::IO::Stream>,
            pub _encoding: __il::Gc<crate::System::Text::Encoding>,
            pub _decoder: __il::Gc<crate::System::Text::Decoder>,
            pub _byteBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _charBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _charPos: i32,
            pub _charLen: i32,
            pub _byteLen: i32,
            pub _bytePos: i32,
            pub _maxCharsPerBuffer: i32,
            pub _detectEncoding: bool,
            pub _checkPreamble: bool,
            pub _isBlocked: bool,
            pub _closable: bool,
            pub _asyncReadTask: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        types {
            #[cfg(feature = "System+IO+StreamReader+NullStreamReader")]
            pub NullStreamReader = crate::System::IO::StreamReader_NullStreamReader;
        }
        methods {
            inst fn CheckAsyncTaskInProgress();
            virtual(7) fn Close();
            inst fn CompressBuffer(n: i32);
            inst fn DataAvailable() -> bool;
            inst fn DetectEncoding();
            virtual(8) fn Dispose(disposing: bool);
            inst fn Init_Encoding__cordl_bool_i32__cordl_bool0(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, detectEncodingFromByteOrderMarks: bool, bufferSize: i32, leaveOpen: bool) = "Init";
            inst fn Init_Stream1(stream: __il::Gc<crate::System::IO::Stream>) = "Init";
            inst fn IsPreamble() -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString6(path: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Encoding8(path: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_Il2CppString_Encoding__cordl_bool9(path: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>, detectEncodingFromByteOrderMarks: bool);
            ctor fn New_Il2CppString_Encoding__cordl_bool_i32_10(path: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>, detectEncodingFromByteOrderMarks: bool, bufferSize: i32);
            ctor fn New_Il2CppString__cordl_bool7(path: __il::Gc<__il::Il2CppString>, detectEncodingFromByteOrderMarks: bool);
            ctor fn New_Stream1(stream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_Stream_Encoding3(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_Stream_Encoding__cordl_bool4(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, detectEncodingFromByteOrderMarks: bool);
            ctor fn New_Stream_Encoding__cordl_bool_i32__cordl_bool5(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, detectEncodingFromByteOrderMarks: bool, bufferSize: i32, leaveOpen: bool);
            ctor fn New_Stream__cordl_bool2(stream: __il::Gc<crate::System::IO::Stream>, detectEncodingFromByteOrderMarks: bool);
            virtual(9) fn Peek() -> i32;
            virtual(15) fn ReadAsync(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(16) fn ReadAsyncInternal(buffer: crate::System::Memory_1<__il::Il2CppChar>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask_1<i32>;
            inst fn ReadBufferAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(19) fn ReadBuffer_0() -> i32 = "ReadBuffer";
            inst fn ReadBuffer_Span_1_ByRefMut1(userBuffer: crate::System::Span_1<__il::Il2CppChar>, readToUserBuffer: __il::ByRefMut<bool>) -> i32 = "ReadBuffer";
            virtual(14) fn ReadLine() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadSpan(buffer: crate::System::Span_1<__il::Il2CppChar>) -> i32;
            virtual(13) fn ReadToEnd() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn Read_0() -> i32 = "Read";
            virtual(11) fn Read_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32 = "Read";
            virtual(12) fn Read_Span_1_2(buffer: crate::System::Span_1<__il::Il2CppChar>) -> i32 = "Read";
            static fn ThrowAsyncIOInProgress();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString6(path: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Encoding8(path: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_Il2CppString_Encoding__cordl_bool9(path: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>, detectEncodingFromByteOrderMarks: bool) = ".ctor";
            inst fn _ctor_Il2CppString_Encoding__cordl_bool_i32_10(path: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>, detectEncodingFromByteOrderMarks: bool, bufferSize: i32) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool7(path: __il::Gc<__il::Il2CppString>, detectEncodingFromByteOrderMarks: bool) = ".ctor";
            inst fn _ctor_Stream1(stream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_Stream_Encoding3(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_Stream_Encoding__cordl_bool4(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, detectEncodingFromByteOrderMarks: bool) = ".ctor";
            inst fn _ctor_Stream_Encoding__cordl_bool_i32__cordl_bool5(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, detectEncodingFromByteOrderMarks: bool, bufferSize: i32, leaveOpen: bool) = ".ctor";
            inst fn _ctor_Stream__cordl_bool2(stream: __il::Gc<crate::System::IO::Stream>, detectEncodingFromByteOrderMarks: bool) = ".ctor";
            virtual(18) fn get_BaseStream() -> __il::Gc<crate::System::IO::Stream>;
            virtual(17) fn get_CurrentEncoding() -> __il::Gc<crate::System::Text::Encoding>;
            inst fn get_EndOfStream() -> bool;
            inst fn get_LeaveOpen() -> bool;
        }
    }
}
