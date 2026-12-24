use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonTextWriter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonTextWriter", feature = "Newtonsoft+Json+JsonTextWriter")]
    class JsonTextWriter: crate::Newtonsoft::Json::JsonWriter {
        fields {
            pub _safeAsync: bool,
            pub _writer: __il::Gc<crate::System::IO::TextWriter>,
            pub _base64Encoder: __il::Gc<crate::Newtonsoft::Json::Utilities::Base64Encoder>,
            pub _indentChar: __il::Il2CppChar,
            pub _indentation: i32,
            pub _quoteChar: __il::Il2CppChar,
            pub _quoteName: bool,
            pub _charEscapeFlags: __il::Gc<__il::Il2CppArray<bool>>,
            pub _writeBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _arrayPool: __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>,
            pub _indentChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
        }
        consts {
            IndentCharBufferSize: i32 = 12i32;
        }
        methods {
            virtual(67) fn Close();
            virtual(5) fn CloseAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn CloseBufferAndWriter();
            inst fn CloseBufferAndWriterAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DoCloseAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DoFlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DoWriteCommentAsync(text: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DoWriteEndAsync(token: crate::Newtonsoft::Json::JsonToken, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DoWriteIndentAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DoWriteIndentSpaceAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DoWriteNullAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DoWritePropertyNameAsync_Il2CppString_CancellationToken0(name: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWritePropertyNameAsync";
            inst fn DoWritePropertyNameAsync_Il2CppString__cordl_bool_CancellationToken2(name: __il::Gc<__il::Il2CppString>, escape: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWritePropertyNameAsync";
            inst fn DoWritePropertyNameAsync_Task_Il2CppString_CancellationToken1(task: __il::Gc<crate::System::Threading::Tasks::Task>, name: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWritePropertyNameAsync";
            inst fn DoWriteRawAsync(json: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DoWriteRawValueAsync_Il2CppString_CancellationToken0(json: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteRawValueAsync";
            inst fn DoWriteRawValueAsync_Task_Il2CppString_CancellationToken1(task: __il::Gc<crate::System::Threading::Tasks::Task>, json: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteRawValueAsync";
            inst fn DoWriteStartArrayAsync_CancellationToken0(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteStartArrayAsync";
            inst fn DoWriteStartArrayAsync_Task_CancellationToken1(task: __il::Gc<crate::System::Threading::Tasks::Task>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteStartArrayAsync";
            inst fn DoWriteStartConstructorAsync(name: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DoWriteStartObjectAsync_CancellationToken0(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteStartObjectAsync";
            inst fn DoWriteStartObjectAsync_Task_CancellationToken1(task: __il::Gc<crate::System::Threading::Tasks::Task>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteStartObjectAsync";
            inst fn DoWriteUndefinedAsync_CancellationToken0(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteUndefinedAsync";
            inst fn DoWriteUndefinedAsync_Task_CancellationToken1(task: __il::Gc<crate::System::Threading::Tasks::Task>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteUndefinedAsync";
            inst fn DoWriteValueAsync_DateTimeOffset_CancellationToken7(value: crate::System::DateTimeOffset, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_DateTime_CancellationToken5(value: crate::System::DateTime, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Decimal_CancellationToken9(value: crate::System::Decimal, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Guid_CancellationToken11(value: crate::System::Guid, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Il2CppChar_CancellationToken3(value: __il::Il2CppChar, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Il2CppString_CancellationToken17(value: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken1(value: crate::System::Nullable_1<bool>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken10(value: crate::System::Nullable_1<crate::System::Decimal>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken12(value: crate::System::Nullable_1<crate::System::Guid>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken13(value: crate::System::Nullable_1<i32>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken14(value: crate::System::Nullable_1<i64>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken15(value: crate::System::Nullable_1<i8>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken16(value: crate::System::Nullable_1<i16>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken2(value: crate::System::Nullable_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken20(value: crate::System::Nullable_1<crate::System::TimeSpan>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken21(value: crate::System::Nullable_1<u32>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken22(value: crate::System::Nullable_1<u64>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken23(value: crate::System::Nullable_1<u16>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken4(value: crate::System::Nullable_1<__il::Il2CppChar>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken6(value: crate::System::Nullable_1<crate::System::DateTime>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Nullable_1_CancellationToken8(value: crate::System::Nullable_1<crate::System::DateTimeOffset>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_Task_Il2CppString_CancellationToken18(task: __il::Gc<crate::System::Threading::Tasks::Task>, value: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync_TimeSpan_CancellationToken19(value: crate::System::TimeSpan, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueAsync__cordl_bool_CancellationToken0(value: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "DoWriteValueAsync";
            inst fn DoWriteValueDelimiterAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DoWriteWhitespaceAsync(ws: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn EnsureWriteBuffer_1() = "EnsureWriteBuffer";
            inst fn EnsureWriteBuffer_i32_i32_0(length: i32, copyTo: i32) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>> = "EnsureWriteBuffer";
            virtual(66) fn Flush();
            virtual(6) fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New(textWriter: __il::Gc<crate::System::IO::TextWriter>);
            virtual(65) fn OnStringEscapeHandlingChanged();
            inst fn SetIndentChars() -> i32;
            inst fn UpdateCharEscapeFlags();
            virtual(124) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(20) fn WriteCommentAsync(text: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteDigitsAsync(uvalue: u64, negative: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(78) fn WriteEnd(token: crate::Newtonsoft::Json::JsonToken);
            virtual(13) fn WriteEndArrayAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(12) fn WriteEndAsync_CancellationToken1(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteEndAsync";
            virtual(7) fn WriteEndAsync_JsonToken_CancellationToken0(token: crate::Newtonsoft::Json::JsonToken, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteEndAsync";
            virtual(14) fn WriteEndConstructorAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(15) fn WriteEndObjectAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteEscapedString(value: __il::Gc<__il::Il2CppString>, quote: bool);
            inst fn WriteEscapedStringAsync(value: __il::Gc<__il::Il2CppString>, quote: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(79) fn WriteIndent();
            virtual(8) fn WriteIndentAsync_CancellationToken0(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteIndentAsync";
            inst fn WriteIndentAsync_i32_i32_CancellationToken1(currentIndentCount: i32, newLineLen: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteIndentAsync";
            virtual(81) fn WriteIndentSpace();
            virtual(10) fn WriteIndentSpaceAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteIntegerValueAsync_Task_u64__cordl_bool_CancellationToken1(task: __il::Gc<crate::System::Threading::Tasks::Task>, uvalue: u64, negative: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteIntegerValueAsync";
            inst fn WriteIntegerValueAsync_i64_CancellationToken2(value: i64, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteIntegerValueAsync";
            inst fn WriteIntegerValueAsync_u64_CancellationToken3(uvalue: u64, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteIntegerValueAsync";
            inst fn WriteIntegerValueAsync_u64__cordl_bool_CancellationToken0(uvalue: u64, negative: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteIntegerValueAsync";
            inst fn WriteIntegerValue_i32_2(value: i32) = "WriteIntegerValue";
            inst fn WriteIntegerValue_i64_0(value: i64) = "WriteIntegerValue";
            inst fn WriteIntegerValue_u32__cordl_bool3(value: u32, negative: bool) = "WriteIntegerValue";
            inst fn WriteIntegerValue_u64__cordl_bool1(value: u64, negative: bool) = "WriteIntegerValue";
            virtual(82) fn WriteNull();
            virtual(16) fn WriteNullAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteNumberToBuffer_u32_1(value: u32, negative: bool) -> i32 = "WriteNumberToBuffer";
            inst fn WriteNumberToBuffer_u64_0(value: u64, negative: bool) -> i32 = "WriteNumberToBuffer";
            virtual(17) fn WritePropertyNameAsync_CancellationToken0(name: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WritePropertyNameAsync";
            virtual(18) fn WritePropertyNameAsync__cordl_bool_CancellationToken1(name: __il::Gc<__il::Il2CppString>, escape: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WritePropertyNameAsync";
            virtual(74) fn WritePropertyName_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = "WritePropertyName";
            virtual(75) fn WritePropertyName__cordl_bool1(name: __il::Gc<__il::Il2CppString>, escape: bool) = "WritePropertyName";
            virtual(84) fn WriteRaw(json: __il::Gc<__il::Il2CppString>);
            virtual(11) fn WriteRawAsync(json: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(21) fn WriteRawValueAsync(json: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(70) fn WriteStartArray();
            virtual(19) fn WriteStartArrayAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(72) fn WriteStartConstructor(name: __il::Gc<__il::Il2CppString>);
            virtual(22) fn WriteStartConstructorAsync(name: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(68) fn WriteStartObject();
            virtual(23) fn WriteStartObjectAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(83) fn WriteUndefined();
            virtual(63) fn WriteUndefinedAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteValueAsync_BigInteger_CancellationToken25(value: crate::System::Numerics::BigInteger, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(34) fn WriteValueAsync_DateTimeOffset_CancellationToken9(value: crate::System::DateTimeOffset, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(32) fn WriteValueAsync_DateTime_CancellationToken7(value: crate::System::DateTime, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(36) fn WriteValueAsync_Decimal_CancellationToken11(value: crate::System::Decimal, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(42) fn WriteValueAsync_Guid_CancellationToken19(value: crate::System::Guid, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(29) fn WriteValueAsync_Il2CppArray_CancellationToken4(value: __il::Gc<__il::Il2CppArray<u8>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(30) fn WriteValueAsync_Il2CppChar_CancellationToken5(value: __il::Il2CppChar, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(48) fn WriteValueAsync_Il2CppObject_CancellationToken26(value: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(53) fn WriteValueAsync_Il2CppString_CancellationToken31(value: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(26) fn WriteValueAsync_Nullable_1_CancellationToken1(value: crate::System::Nullable_1<bool>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(35) fn WriteValueAsync_Nullable_1_CancellationToken10(value: crate::System::Nullable_1<crate::System::DateTimeOffset>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(37) fn WriteValueAsync_Nullable_1_CancellationToken12(value: crate::System::Nullable_1<crate::System::Decimal>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(39) fn WriteValueAsync_Nullable_1_CancellationToken15(value: crate::System::Nullable_1<f64>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(41) fn WriteValueAsync_Nullable_1_CancellationToken18(value: crate::System::Nullable_1<f32>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(43) fn WriteValueAsync_Nullable_1_CancellationToken20(value: crate::System::Nullable_1<crate::System::Guid>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(45) fn WriteValueAsync_Nullable_1_CancellationToken22(value: crate::System::Nullable_1<i32>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(47) fn WriteValueAsync_Nullable_1_CancellationToken24(value: crate::System::Nullable_1<i64>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(50) fn WriteValueAsync_Nullable_1_CancellationToken28(value: crate::System::Nullable_1<i8>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(28) fn WriteValueAsync_Nullable_1_CancellationToken3(value: crate::System::Nullable_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(52) fn WriteValueAsync_Nullable_1_CancellationToken30(value: crate::System::Nullable_1<i16>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(55) fn WriteValueAsync_Nullable_1_CancellationToken33(value: crate::System::Nullable_1<crate::System::TimeSpan>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(57) fn WriteValueAsync_Nullable_1_CancellationToken35(value: crate::System::Nullable_1<u32>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(59) fn WriteValueAsync_Nullable_1_CancellationToken37(value: crate::System::Nullable_1<u64>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(62) fn WriteValueAsync_Nullable_1_CancellationToken40(value: crate::System::Nullable_1<u16>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(31) fn WriteValueAsync_Nullable_1_CancellationToken6(value: crate::System::Nullable_1<__il::Il2CppChar>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(33) fn WriteValueAsync_Nullable_1_CancellationToken8(value: crate::System::Nullable_1<crate::System::DateTime>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(54) fn WriteValueAsync_TimeSpan_CancellationToken32(value: crate::System::TimeSpan, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(60) fn WriteValueAsync_Uri_CancellationToken38(value: __il::Gc<crate::System::Uri>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(25) fn WriteValueAsync__cordl_bool_CancellationToken0(value: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(40) fn WriteValueAsync_f32_CancellationToken16(value: f32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            inst fn WriteValueAsync_f32__cordl_bool_CancellationToken17(value: f32, nullable: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(38) fn WriteValueAsync_f64_CancellationToken13(value: f64, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            inst fn WriteValueAsync_f64__cordl_bool_CancellationToken14(value: f64, nullable: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(51) fn WriteValueAsync_i16_CancellationToken29(value: i16, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(44) fn WriteValueAsync_i32_CancellationToken21(value: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(46) fn WriteValueAsync_i64_CancellationToken23(value: i64, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(49) fn WriteValueAsync_i8_CancellationToken27(value: i8, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(61) fn WriteValueAsync_u16_CancellationToken39(value: u16, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(56) fn WriteValueAsync_u32_CancellationToken34(value: u32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(58) fn WriteValueAsync_u64_CancellationToken36(value: u64, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(27) fn WriteValueAsync_u8_CancellationToken2(value: u8, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(80) fn WriteValueDelimiter();
            virtual(9) fn WriteValueDelimiterAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteValueInternal(value: __il::Gc<__il::Il2CppString>, token: crate::Newtonsoft::Json::JsonToken);
            inst fn WriteValueInternalAsync_JsonToken0(token: crate::Newtonsoft::Json::JsonToken, value: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueInternalAsync";
            inst fn WriteValueInternalAsync_Task1(task: __il::Gc<crate::System::Threading::Tasks::Task>, value: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueInternalAsync";
            inst fn WriteValueNonNullAsync(value: __il::Gc<__il::Il2CppArray<u8>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteValueNotNullAsync_Task_Uri_CancellationToken1(task: __il::Gc<crate::System::Threading::Tasks::Task>, value: __il::Gc<crate::System::Uri>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueNotNullAsync";
            inst fn WriteValueNotNullAsync_Uri_CancellationToken0(value: __il::Gc<crate::System::Uri>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueNotNullAsync";
            inst fn WriteValueToBuffer_DateTime0(value: crate::System::DateTime) -> i32 = "WriteValueToBuffer";
            inst fn WriteValueToBuffer_DateTimeOffset1(value: crate::System::DateTimeOffset) -> i32 = "WriteValueToBuffer";
            virtual(100) fn WriteValue_DateTime17(value: crate::System::DateTime) = "WriteValue";
            virtual(101) fn WriteValue_DateTimeOffset19(value: crate::System::DateTimeOffset) = "WriteValue";
            virtual(99) fn WriteValue_Decimal16(value: crate::System::Decimal) = "WriteValue";
            virtual(102) fn WriteValue_Guid20(value: crate::System::Guid) = "WriteValue";
            virtual(121) fn WriteValue_Il2CppArray18(value: __il::Gc<__il::Il2CppArray<u8>>) = "WriteValue";
            virtual(96) fn WriteValue_Il2CppChar13(value: __il::Il2CppChar) = "WriteValue";
            virtual(123) fn WriteValue_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(86) fn WriteValue_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "WriteValue";
            virtual(108) fn WriteValue_Nullable_1_7(value: crate::System::Nullable_1<f32>) = "WriteValue";
            virtual(109) fn WriteValue_Nullable_1_9(value: crate::System::Nullable_1<f64>) = "WriteValue";
            virtual(103) fn WriteValue_TimeSpan21(value: crate::System::TimeSpan) = "WriteValue";
            virtual(122) fn WriteValue_Uri22(value: __il::Gc<crate::System::Uri>) = "WriteValue";
            virtual(93) fn WriteValue__cordl_bool10(value: bool) = "WriteValue";
            virtual(91) fn WriteValue_f32_6(value: f32) = "WriteValue";
            virtual(92) fn WriteValue_f64_8(value: f64) = "WriteValue";
            virtual(94) fn WriteValue_i16_11(value: i16) = "WriteValue";
            virtual(87) fn WriteValue_i32_2(value: i32) = "WriteValue";
            virtual(89) fn WriteValue_i64_4(value: i64) = "WriteValue";
            virtual(98) fn WriteValue_i8_15(value: i8) = "WriteValue";
            virtual(95) fn WriteValue_u16_12(value: u16) = "WriteValue";
            virtual(88) fn WriteValue_u32_3(value: u32) = "WriteValue";
            virtual(90) fn WriteValue_u64_5(value: u64) = "WriteValue";
            virtual(97) fn WriteValue_u8_14(value: u8) = "WriteValue";
            virtual(125) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            virtual(64) fn WriteWhitespaceAsync(ws: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor(textWriter: __il::Gc<crate::System::IO::TextWriter>) = ".ctor";
            inst fn get_ArrayPool() -> __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>;
            inst fn get_Base64Encoder() -> __il::Gc<crate::Newtonsoft::Json::Utilities::Base64Encoder>;
            inst fn get_IndentChar() -> __il::Il2CppChar;
            inst fn get_Indentation() -> i32;
            inst fn get_QuoteChar() -> __il::Il2CppChar;
            inst fn get_QuoteName() -> bool;
            inst fn set_ArrayPool(value: __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>);
            inst fn set_IndentChar(value: __il::Il2CppChar);
            inst fn set_Indentation(value: i32);
            inst fn set_QuoteChar(value: __il::Il2CppChar);
            inst fn set_QuoteName(value: bool);
        }
    }
}
