use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonTextReader")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonTextReader", feature = "Newtonsoft+Json+JsonTextReader")]
    class JsonTextReader: crate::Newtonsoft::Json::JsonReader, fields_at = 0x72 {
        implements {
            crate::Newtonsoft::Json::IJsonLineInfo,
        }
        fields {
            pub _safeAsync: bool,
            pub _reader: __il::Gc<crate::System::IO::TextReader>,
            pub _chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _charsUsed: i32,
            pub _charPos: i32,
            pub _lineStartPos: i32,
            pub _lineNumber: i32,
            pub _isEndOfFile: bool,
            pub _stringBuffer: crate::Newtonsoft::Json::Utilities::StringBuffer,
            pub _stringReference: crate::Newtonsoft::Json::Utilities::StringReference,
            pub _arrayPool: __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>,
            pub _PropertyNameTable_k__BackingField: __il::Gc<crate::Newtonsoft::Json::JsonNameTable>,
        }
        consts {
            LargeBufferLength: i32 = 1073741823i32;
            MaximumJavascriptIntegerCharacterLength: i32 = 380i32;
            UnicodeReplacementChar: __il::Il2CppChar = __il::Il2CppChar('\u{fffd}' as u16);
        }
        methods {
            static fn BigIntegerParse(number: __il::Gc<__il::Il2CppString>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject>;
            static fn BlockCopyChars(src: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, srcOffset: i32, dst: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, dstOffset: i32, count: i32);
            inst fn ClearRecentString();
            virtual(31) fn Close();
            inst fn ConvertUnicode(enoughChars: bool) -> __il::Il2CppChar;
            inst fn CreateUnexpectedCharacterException(c: __il::Il2CppChar) -> __il::Gc<crate::Newtonsoft::Json::JsonReaderException>;
            inst fn DoReadAsBooleanAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<bool>>>;
            inst fn DoReadAsBytesAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<u8>>>>;
            inst fn DoReadAsDateTimeAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<crate::System::DateTime>>>;
            inst fn DoReadAsDateTimeOffsetAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<crate::System::DateTimeOffset>>>;
            inst fn DoReadAsDecimalAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<crate::System::Decimal>>>;
            inst fn DoReadAsDoubleAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<f64>>>;
            inst fn DoReadAsInt32Async(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<i32>>>;
            inst fn DoReadAsStringAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn DoReadAsync_CancellationToken0(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>> = "DoReadAsync";
            inst fn DoReadAsync_Task_1_CancellationToken1(task: __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>> = "DoReadAsync";
            inst fn EatWhitespace();
            inst fn EatWhitespaceAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn EndComment(setToken: bool, initialPosition: i32, endPosition: i32);
            inst fn EnsureBuffer();
            inst fn EnsureBufferNotEmpty();
            inst fn EnsureChars(relativePosition: i32, append: bool) -> bool;
            inst fn EnsureCharsAsync(relativePosition: i32, append: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn FinishReadQuotedNumber(readType: crate::Newtonsoft::Json::ReadType) -> __il::Gc<__il::Il2CppObject>;
            inst fn FinishReadQuotedStringValue(readType: crate::Newtonsoft::Json::ReadType) -> __il::Gc<__il::Il2CppObject>;
            inst fn FinishReadStringIntoBuffer(charPos: i32, initialPosition: i32, lastWritePosition: i32);
            inst fn HandleNull();
            inst fn HandleNullAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn HasLineInfo() -> bool;
            inst fn IsSeparator(c: __il::Il2CppChar) -> bool;
            inst fn MatchAndSetAsync(value: __il::Gc<__il::Il2CppString>, newToken: crate::Newtonsoft::Json::JsonToken, tokenValue: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn MatchValueAsync(value: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn MatchValueWithTrailingSeparator(value: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn MatchValueWithTrailingSeparatorAsync(value: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn MatchValue_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> bool = "MatchValue";
            inst fn MatchValue__cordl_bool_Il2CppString1(enoughChars: bool, value: __il::Gc<__il::Il2CppString>) -> bool = "MatchValue";
            ctor fn New(reader: __il::Gc<crate::System::IO::TextReader>);
            inst fn OnNewLine(pos: i32);
            inst fn ParseComment(setToken: bool);
            inst fn ParseCommentAsync(setToken: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ParseConstructor();
            inst fn ParseConstructorAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ParseFalse();
            inst fn ParseFalseAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ParseNull();
            inst fn ParseNullAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ParseNumber(readType: crate::Newtonsoft::Json::ReadType);
            inst fn ParseNumberAsync(readType: crate::Newtonsoft::Json::ReadType, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ParseNumberNaNAsync(readType: crate::Newtonsoft::Json::ReadType, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn ParseNumberNaN_ReadType0(readType: crate::Newtonsoft::Json::ReadType) -> __il::Gc<__il::Il2CppObject> = "ParseNumberNaN";
            inst fn ParseNumberNaN__cordl_bool1(readType: crate::Newtonsoft::Json::ReadType, matched: bool) -> __il::Gc<__il::Il2CppObject> = "ParseNumberNaN";
            inst fn ParseNumberNegativeInfinityAsync(readType: crate::Newtonsoft::Json::ReadType, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn ParseNumberNegativeInfinity_ReadType0(readType: crate::Newtonsoft::Json::ReadType) -> __il::Gc<__il::Il2CppObject> = "ParseNumberNegativeInfinity";
            inst fn ParseNumberNegativeInfinity__cordl_bool1(readType: crate::Newtonsoft::Json::ReadType, matched: bool) -> __il::Gc<__il::Il2CppObject> = "ParseNumberNegativeInfinity";
            inst fn ParseNumberPositiveInfinityAsync(readType: crate::Newtonsoft::Json::ReadType, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn ParseNumberPositiveInfinity_ReadType0(readType: crate::Newtonsoft::Json::ReadType) -> __il::Gc<__il::Il2CppObject> = "ParseNumberPositiveInfinity";
            inst fn ParseNumberPositiveInfinity__cordl_bool1(readType: crate::Newtonsoft::Json::ReadType, matched: bool) -> __il::Gc<__il::Il2CppObject> = "ParseNumberPositiveInfinity";
            inst fn ParseObject() -> bool;
            inst fn ParseObjectAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn ParsePostValue(ignoreComments: bool) -> bool;
            inst fn ParsePostValueAsync(ignoreComments: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn ParseProperty() -> bool;
            inst fn ParsePropertyAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn ParseReadNumber(readType: crate::Newtonsoft::Json::ReadType, firstChar: __il::Il2CppChar, initialPosition: i32);
            inst fn ParseReadString(quote: __il::Il2CppChar, readType: crate::Newtonsoft::Json::ReadType);
            inst fn ParseString(quote: __il::Il2CppChar, readType: crate::Newtonsoft::Json::ReadType);
            inst fn ParseStringAsync(quote: __il::Il2CppChar, readType: crate::Newtonsoft::Json::ReadType, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ParseTrue();
            inst fn ParseTrueAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ParseUndefined();
            inst fn ParseUndefinedAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ParseUnicode() -> __il::Il2CppChar;
            inst fn ParseUnicodeAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Il2CppChar>>;
            inst fn ParseUnquotedProperty();
            inst fn ParseUnquotedPropertyAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ParseValue() -> bool;
            inst fn ParseValueAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn PrepareBufferForReadData(append: bool, charsRequired: i32);
            inst fn ProcessCarriageReturn(append: bool);
            inst fn ProcessCarriageReturnAsync_Task_1_1(task: __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "ProcessCarriageReturnAsync";
            inst fn ProcessCarriageReturnAsync__cordl_bool_CancellationToken0(append: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "ProcessCarriageReturnAsync";
            inst fn ProcessLineFeed();
            inst fn ProcessValueComma();
            virtual(21) fn Read() -> bool;
            virtual(26) fn ReadAsBoolean() -> crate::System::Nullable_1<bool>;
            virtual(6) fn ReadAsBooleanAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<bool>>>;
            virtual(24) fn ReadAsBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(7) fn ReadAsBytesAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<u8>>>>;
            virtual(28) fn ReadAsDateTime() -> crate::System::Nullable_1<crate::System::DateTime>;
            virtual(8) fn ReadAsDateTimeAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<crate::System::DateTime>>>;
            virtual(29) fn ReadAsDateTimeOffset() -> crate::System::Nullable_1<crate::System::DateTimeOffset>;
            virtual(9) fn ReadAsDateTimeOffsetAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<crate::System::DateTimeOffset>>>;
            virtual(27) fn ReadAsDecimal() -> crate::System::Nullable_1<crate::System::Decimal>;
            virtual(10) fn ReadAsDecimalAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<crate::System::Decimal>>>;
            virtual(25) fn ReadAsDouble() -> crate::System::Nullable_1<f64>;
            virtual(11) fn ReadAsDoubleAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<f64>>>;
            virtual(22) fn ReadAsInt32() -> crate::System::Nullable_1<i32>;
            virtual(12) fn ReadAsInt32Async(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<i32>>>;
            virtual(23) fn ReadAsString() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn ReadAsStringAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            virtual(5) fn ReadAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn ReadChars(relativePosition: i32, append: bool) -> bool;
            inst fn ReadCharsAsync(relativePosition: i32, append: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn ReadDataAsync_CancellationToken0(append: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>> = "ReadDataAsync";
            inst fn ReadDataAsync_i32_CancellationToken1(append: bool, charsRequired: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>> = "ReadDataAsync";
            inst fn ReadData__cordl_bool0(append: bool) -> i32 = "ReadData";
            inst fn ReadData_i32_1(append: bool, charsRequired: i32) -> i32 = "ReadData";
            inst fn ReadFinished();
            inst fn ReadFinishedAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ReadFromFinishedAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn ReadIntoWrappedTypeObjectAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ReadNullChar() -> bool;
            inst fn ReadNullCharAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn ReadNumberCharIntoBuffer(currentChar: __il::Il2CppChar, charPos: i32) -> bool;
            inst fn ReadNumberIntoBuffer();
            inst fn ReadNumberIntoBufferAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ReadNumberValue(readType: crate::Newtonsoft::Json::ReadType) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadNumberValueAsync(readType: crate::Newtonsoft::Json::ReadType, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn ReadStringIntoBuffer(quote: __il::Il2CppChar);
            inst fn ReadStringIntoBufferAsync(quote: __il::Il2CppChar, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ReadStringValue(readType: crate::Newtonsoft::Json::ReadType) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadStringValueAsync(readType: crate::Newtonsoft::Json::ReadType, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn ReadUnquotedPropertyReportIfDone(currentChar: __il::Il2CppChar, initialPosition: i32) -> bool;
            inst fn SetNewLine(hasNextChar: bool);
            inst fn ShiftBufferIfNeeded();
            inst fn ThrowReaderError(message: __il::Gc<__il::Il2CppString>, ex: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::Newtonsoft::Json::JsonReaderException>;
            inst fn ValidIdentifierChar(value: __il::Il2CppChar) -> bool;
            inst fn WriteCharToBuffer(writeChar: __il::Il2CppChar, lastWritePosition: i32, writeToPosition: i32);
            inst fn _ctor(reader: __il::Gc<crate::System::IO::TextReader>) = ".ctor";
            inst fn get_ArrayPool() -> __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>;
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            inst fn get_PropertyNameTable() -> __il::Gc<crate::Newtonsoft::Json::JsonNameTable>;
            inst fn set_ArrayPool(value: __il::Gc<crate::Newtonsoft::Json::IArrayPool_1<__il::Il2CppChar>>);
            inst fn set_PropertyNameTable(value: __il::Gc<crate::Newtonsoft::Json::JsonNameTable>);
        }
    }
}
