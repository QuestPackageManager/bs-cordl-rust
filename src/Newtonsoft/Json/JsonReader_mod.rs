use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonReader")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonReader", feature = "Newtonsoft+Json+JsonReader")]
    class JsonReader: __il::Il2CppObject, contract = JsonReader_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _tokenType: crate::Newtonsoft::Json::JsonToken,
            pub _value: __il::Gc<__il::Il2CppObject>,
            pub _quoteChar: __il::Il2CppChar,
            pub _currentState: crate::Newtonsoft::Json::JsonReader_State,
            pub _currentPosition: crate::Newtonsoft::Json::JsonPosition,
            pub _culture: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub _dateTimeZoneHandling: crate::Newtonsoft::Json::DateTimeZoneHandling,
            pub _maxDepth: crate::System::Nullable_1<i32>,
            pub _hasExceededMaxDepth: bool,
            pub _dateParseHandling: crate::Newtonsoft::Json::DateParseHandling,
            pub _floatParseHandling: crate::Newtonsoft::Json::FloatParseHandling,
            pub _dateFormatString: __il::Gc<__il::Il2CppString>,
            pub _stack: __il::Gc<crate::System::Collections::Generic::List_1<crate::Newtonsoft::Json::JsonPosition>>,
            pub _CloseInput_k__BackingField: bool,
            pub _SupportMultipleContent_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+JsonReader+State")]
            pub State = crate::Newtonsoft::Json::JsonReader_State;
        }
        methods {
            virtual(31) fn Close();
            inst fn CreateUnexpectedEndException() -> __il::Gc<crate::Newtonsoft::Json::JsonReaderException>;
            virtual(30) fn Dispose(disposing: bool);
            inst fn GetContentToken() -> crate::Newtonsoft::Json::JsonToken;
            inst fn GetPosition(depth: i32) -> crate::Newtonsoft::Json::JsonPosition;
            inst fn GetTypeForCloseToken(token: crate::Newtonsoft::Json::JsonToken) -> crate::Newtonsoft::Json::JsonContainerType;
            inst fn MoveToContent() -> bool;
            inst fn MoveToContentAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn MoveToContentFromNonContentAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New();
            inst fn Peek() -> crate::Newtonsoft::Json::JsonContainerType;
            inst fn Pop() -> crate::Newtonsoft::Json::JsonContainerType;
            inst fn Push(value: crate::Newtonsoft::Json::JsonContainerType);
            abstract(21) fn Read() -> bool;
            inst fn ReadAndAssert();
            inst fn ReadAndMoveToContent() -> bool;
            inst fn ReadAndMoveToContentAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn ReadArrayElementIntoByteArrayReportDone(buffer: __il::Gc<crate::System::Collections::Generic::List_1<u8>>) -> bool;
            inst fn ReadArrayIntoByteArray() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ReadArrayIntoByteArrayAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<u8>>>>;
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
            inst fn ReadBooleanString(s: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<bool>;
            inst fn ReadDateTimeOffsetString(s: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<crate::System::DateTimeOffset>;
            inst fn ReadDateTimeString(s: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<crate::System::DateTime>;
            inst fn ReadDecimalString(s: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<crate::System::Decimal>;
            inst fn ReadDoubleString(s: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<f64>;
            inst fn ReadForType(contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, hasConverter: bool) -> bool;
            inst fn ReadForTypeAndAssert(contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, hasConverter: bool);
            inst fn ReadInt32String(s: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<i32>;
            inst fn ReadIntoWrappedTypeObject();
            inst fn ReaderReadAndAssert();
            inst fn ReaderReadAndAssertAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn SetFinished();
            inst fn SetPostValueState(updateIndex: bool);
            inst fn SetStateBasedOnCurrent();
            inst fn SetToken_Il2CppObject1(newToken: crate::Newtonsoft::Json::JsonToken, value: __il::Gc<__il::Il2CppObject>) = "SetToken";
            inst fn SetToken_Il2CppObject__cordl_bool2(newToken: crate::Newtonsoft::Json::JsonToken, value: __il::Gc<__il::Il2CppObject>, updateIndex: bool) = "SetToken";
            inst fn SetToken_JsonToken0(newToken: crate::Newtonsoft::Json::JsonToken) = "SetToken";
            inst fn Skip();
            inst fn SkipAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn UpdateScopeWithFinishedValue();
            inst fn ValidateEnd(endToken: crate::Newtonsoft::Json::JsonToken);
            inst fn _ctor() = ".ctor";
            inst fn get_CloseInput() -> bool;
            inst fn get_Culture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_CurrentState() -> crate::Newtonsoft::Json::JsonReader_State;
            inst fn get_DateFormatString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DateParseHandling() -> crate::Newtonsoft::Json::DateParseHandling;
            inst fn get_DateTimeZoneHandling() -> crate::Newtonsoft::Json::DateTimeZoneHandling;
            virtual(19) fn get_Depth() -> i32;
            inst fn get_FloatParseHandling() -> crate::Newtonsoft::Json::FloatParseHandling;
            inst fn get_MaxDepth() -> crate::System::Nullable_1<i32>;
            virtual(20) fn get_Path() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_QuoteChar() -> __il::Il2CppChar;
            inst fn get_SupportMultipleContent() -> bool;
            virtual(16) fn get_TokenType() -> crate::Newtonsoft::Json::JsonToken;
            virtual(17) fn get_Value() -> __il::Gc<__il::Il2CppObject>;
            virtual(18) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            inst fn set_CloseInput(value: bool);
            inst fn set_Culture(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn set_DateFormatString(value: __il::Gc<__il::Il2CppString>);
            inst fn set_DateParseHandling(value: crate::Newtonsoft::Json::DateParseHandling);
            inst fn set_DateTimeZoneHandling(value: crate::Newtonsoft::Json::DateTimeZoneHandling);
            inst fn set_FloatParseHandling(value: crate::Newtonsoft::Json::FloatParseHandling);
            inst fn set_MaxDepth(value: crate::System::Nullable_1<i32>);
            virtual(15) fn set_QuoteChar(value: __il::Il2CppChar);
            inst fn set_SupportMultipleContent(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonReader+State")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonReader/State")]
    enum JsonReader_State: i32 {
        Array = 6i32,
        ArrayStart = 5i32,
        Closed = 7i32,
        Complete = 1i32,
        Constructor = 10i32,
        ConstructorStart = 9i32,
        Error = 11i32,
        Finished = 12i32,
        Object = 4i32,
        ObjectStart = 3i32,
        PostValue = 8i32,
        Property = 2i32,
        Start = 0i32,
    }
}
