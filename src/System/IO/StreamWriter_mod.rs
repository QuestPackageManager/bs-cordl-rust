use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+StreamWriter")]
cordl_type! {
    #[il2cpp("System.IO", "StreamWriter", feature = "System+IO+StreamWriter")]
    class StreamWriter: crate::System::IO::TextWriter {
        fields {
            pub _stream: __il::Gc<crate::System::IO::Stream>,
            pub _encoding: __il::Gc<crate::System::Text::Encoding>,
            pub _encoder: __il::Gc<crate::System::Text::Encoder>,
            pub _byteBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _charBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _charPos: i32,
            pub _charLen: i32,
            pub _autoFlush: bool,
            pub _haveWrittenPreamble: bool,
            pub _closable: bool,
            pub _asyncWriteTask: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        methods {
            inst fn CheckAsyncTaskInProgress();
            virtual(9) fn Close();
            inst fn CloseStreamFromDispose(disposing: bool);
            virtual(10) fn Dispose(disposing: bool);
            virtual(11) fn DisposeAsync() -> crate::System::Threading::Tasks::ValueTask;
            inst fn DisposeAsyncCore() -> crate::System::Threading::Tasks::ValueTask;
            virtual(29) fn FlushAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn FlushAsyncInternal_StreamWriter__cordl_bool_Il2CppArray_i32__cordl_bool_Encoding_Encoder_Il2CppArray_Stream_CancellationToken1(_this: __il::Gc<crate::System::IO::StreamWriter>, flushStream: bool, flushEncoder: bool, charBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charPos: i32, haveWrittenPreamble: bool, encoding: __il::Gc<crate::System::Text::Encoding>, encoder: __il::Gc<crate::System::Text::Encoder>, byteBuffer: __il::Gc<__il::Il2CppArray<u8>>, stream: __il::Gc<crate::System::IO::Stream>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FlushAsyncInternal";
            inst fn FlushAsyncInternal__cordl_bool_Il2CppArray_i32_CancellationToken0(flushStream: bool, flushEncoder: bool, sCharBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, sCharPos: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FlushAsyncInternal";
            virtual(12) fn Flush_0() = "Flush";
            inst fn Flush__cordl_bool__cordl_bool1(flushStream: bool, flushEncoder: bool) = "Flush";
            inst fn Init(streamArg: __il::Gc<crate::System::IO::Stream>, encodingArg: __il::Gc<crate::System::Text::Encoding>, bufferSize: i32, shouldLeaveOpen: bool);
            ctor fn New_0();
            ctor fn New_Il2CppString5(path: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString__cordl_bool6(path: __il::Gc<__il::Il2CppString>, append: bool);
            ctor fn New_Il2CppString__cordl_bool_Encoding7(path: __il::Gc<__il::Il2CppString>, append: bool, encoding: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_Il2CppString__cordl_bool_Encoding_i32_8(path: __il::Gc<__il::Il2CppString>, append: bool, encoding: __il::Gc<crate::System::Text::Encoding>, bufferSize: i32);
            ctor fn New_Stream1(stream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_Stream_Encoding2(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_Stream_Encoding_i32_3(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, bufferSize: i32);
            ctor fn New_Stream_Encoding_i32__cordl_bool4(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, bufferSize: i32, leaveOpen: bool);
            static fn ThrowAsyncIOInProgress();
            static fn WriteAsyncInternal_Il2CppChar0(_this: __il::Gc<crate::System::IO::StreamWriter>, value: __il::Il2CppChar, charBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charPos: i32, charLen: i32, coreNewLine: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, autoFlush: bool, appendNewLine: bool) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsyncInternal";
            static fn WriteAsyncInternal_Il2CppString1(_this: __il::Gc<crate::System::IO::StreamWriter>, value: __il::Gc<__il::Il2CppString>, charBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charPos: i32, charLen: i32, coreNewLine: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, autoFlush: bool, appendNewLine: bool) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsyncInternal";
            static fn WriteAsyncInternal_ReadOnlyMemory_1_CancellationToken2(_this: __il::Gc<crate::System::IO::StreamWriter>, source: crate::System::ReadOnlyMemory_1<__il::Il2CppChar>, charBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charPos: i32, charLen: i32, coreNewLine: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, autoFlush: bool, appendNewLine: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsyncInternal";
            virtual(28) fn WriteAsync_Il2CppArray_i32_i32_2(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(26) fn WriteAsync_Il2CppChar0(value: __il::Il2CppChar) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(27) fn WriteAsync_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(23) fn WriteLine(value: __il::Gc<__il::Il2CppString>);
            inst fn WriteSpan(buffer: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, appendNewLine: bool);
            virtual(17) fn Write_Il2CppArray1(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = "Write";
            virtual(18) fn Write_Il2CppArray_i32_i32_2(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) = "Write";
            virtual(16) fn Write_Il2CppChar0(value: __il::Il2CppChar) = "Write";
            virtual(19) fn Write_Il2CppString3(value: __il::Gc<__il::Il2CppString>) = "Write";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString5(path: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool6(path: __il::Gc<__il::Il2CppString>, append: bool) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool_Encoding7(path: __il::Gc<__il::Il2CppString>, append: bool, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool_Encoding_i32_8(path: __il::Gc<__il::Il2CppString>, append: bool, encoding: __il::Gc<crate::System::Text::Encoding>, bufferSize: i32) = ".ctor";
            inst fn _ctor_Stream1(stream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_Stream_Encoding2(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_Stream_Encoding_i32_3(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, bufferSize: i32) = ".ctor";
            inst fn _ctor_Stream_Encoding_i32__cordl_bool4(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, bufferSize: i32, leaveOpen: bool) = ".ctor";
            virtual(31) fn get_BaseStream() -> __il::Gc<crate::System::IO::Stream>;
            virtual(13) fn get_Encoding() -> __il::Gc<crate::System::Text::Encoding>;
            inst fn get_LeaveOpen() -> bool;
            static fn get_UTF8NoBOM() -> __il::Gc<crate::System::Text::Encoding>;
            virtual(30) fn set_AutoFlush(value: bool);
            inst fn set_CharPos_Prop(value: i32);
            inst fn set_HaveWrittenPreamble_Prop(value: bool);
        }
    }
}
