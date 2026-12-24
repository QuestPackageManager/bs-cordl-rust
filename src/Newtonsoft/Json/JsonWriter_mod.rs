use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonWriter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonWriter", feature = "Newtonsoft+Json+JsonWriter")]
    class JsonWriter: __il::Il2CppObject, contract = JsonWriter_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _stack: __il::Gc<crate::System::Collections::Generic::List_1<crate::Newtonsoft::Json::JsonPosition>>,
            pub _currentPosition: crate::Newtonsoft::Json::JsonPosition,
            pub _currentState: crate::Newtonsoft::Json::JsonWriter_State,
            pub _formatting: crate::Newtonsoft::Json::Formatting,
            pub _CloseOutput_k__BackingField: bool,
            pub _AutoCompleteOnClose_k__BackingField: bool,
            pub _dateFormatHandling: crate::Newtonsoft::Json::DateFormatHandling,
            pub _dateTimeZoneHandling: crate::Newtonsoft::Json::DateTimeZoneHandling,
            pub _stringEscapeHandling: crate::Newtonsoft::Json::StringEscapeHandling,
            pub _floatFormatHandling: crate::Newtonsoft::Json::FloatFormatHandling,
            pub _dateFormatString: __il::Gc<__il::Il2CppString>,
            pub _culture: __il::Gc<crate::System::Globalization::CultureInfo>,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+JsonWriter+State")]
            pub State = crate::Newtonsoft::Json::JsonWriter_State;
            #[cfg(feature = "Newtonsoft+Json+JsonWriter+__InternalWriteEndAsync_g__AwaitEnd_11_2_d")]
            pub __InternalWriteEndAsync_g__AwaitEnd_11_2_d = crate::Newtonsoft::Json::JsonWriter___InternalWriteEndAsync_g__AwaitEnd_11_2_d;
            #[cfg(feature = "Newtonsoft+Json+JsonWriter+__InternalWriteEndAsync_g__AwaitIndent_11_1_d")]
            pub __InternalWriteEndAsync_g__AwaitIndent_11_1_d = crate::Newtonsoft::Json::JsonWriter___InternalWriteEndAsync_g__AwaitIndent_11_1_d;
            #[cfg(feature = "Newtonsoft+Json+JsonWriter+__InternalWriteEndAsync_g__AwaitProperty_11_0_d")]
            pub __InternalWriteEndAsync_g__AwaitProperty_11_0_d = crate::Newtonsoft::Json::JsonWriter___InternalWriteEndAsync_g__AwaitProperty_11_0_d;
            #[cfg(feature = "Newtonsoft+Json+JsonWriter+__InternalWriteEndAsync_g__AwaitRemaining_11_3_d")]
            pub __InternalWriteEndAsync_g__AwaitRemaining_11_3_d = crate::Newtonsoft::Json::JsonWriter___InternalWriteEndAsync_g__AwaitRemaining_11_3_d;
        }
        methods {
            inst fn AutoComplete(tokenBeingWritten: crate::Newtonsoft::Json::JsonToken);
            inst fn AutoCompleteAll();
            inst fn AutoCompleteAsync_CancellationToken1(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "AutoCompleteAsync";
            inst fn AutoCompleteAsync_JsonToken_CancellationToken0(tokenBeingWritten: crate::Newtonsoft::Json::JsonToken, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "AutoCompleteAsync";
            inst fn AutoCompleteClose(_cordl_type: crate::Newtonsoft::Json::JsonContainerType);
            static fn BuildStateArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::Newtonsoft::Json::JsonWriter_State>>>>;
            inst fn CalculateLevelsToComplete(_cordl_type: crate::Newtonsoft::Json::JsonContainerType) -> i32;
            inst fn CalculateWriteTokenFinalDepth(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> i32;
            inst fn CalculateWriteTokenInitialDepth(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> i32;
            virtual(67) fn Close();
            virtual(5) fn CloseAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn CreateUnsupportedTypeException(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::JsonWriterException>;
            virtual(126) fn Dispose(disposing: bool);
            abstract(66) fn Flush();
            virtual(6) fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GetCloseTokenForType(_cordl_type: crate::Newtonsoft::Json::JsonContainerType) -> crate::Newtonsoft::Json::JsonToken;
            inst fn InternalWriteComment();
            inst fn InternalWriteCommentAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InternalWriteEnd(container: crate::Newtonsoft::Json::JsonContainerType);
            inst fn InternalWriteEndAsync(_cordl_type: crate::Newtonsoft::Json::JsonContainerType, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InternalWritePropertyName(name: __il::Gc<__il::Il2CppString>);
            inst fn InternalWritePropertyNameAsync(name: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InternalWriteRaw();
            inst fn InternalWriteStart(token: crate::Newtonsoft::Json::JsonToken, container: crate::Newtonsoft::Json::JsonContainerType);
            inst fn InternalWriteStartAsync(token: crate::Newtonsoft::Json::JsonToken, container: crate::Newtonsoft::Json::JsonContainerType, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InternalWriteValue(token: crate::Newtonsoft::Json::JsonToken);
            inst fn InternalWriteValueAsync(token: crate::Newtonsoft::Json::JsonToken, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InternalWriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            inst fn IsWriteTokenIncomplete(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, writeChildren: bool, initialDepth: i32) -> bool;
            ctor fn New();
            virtual(65) fn OnStringEscapeHandlingChanged();
            inst fn Peek() -> crate::Newtonsoft::Json::JsonContainerType;
            inst fn Pop() -> crate::Newtonsoft::Json::JsonContainerType;
            inst fn Push(value: crate::Newtonsoft::Json::JsonContainerType);
            static fn ResolveConvertibleValue(convertible: __il::Gc<crate::System::IConvertible>, typeCode: __il::ByRefMut<crate::Newtonsoft::Json::Utilities::PrimitiveTypeCode>, value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            inst fn SetWriteState(token: crate::Newtonsoft::Json::JsonToken, value: __il::Gc<__il::Il2CppObject>);
            inst fn SetWriteStateAsync(token: crate::Newtonsoft::Json::JsonToken, value: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn UpdateCurrentState();
            inst fn UpdateScopeWithFinishedValue();
            virtual(124) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(20) fn WriteCommentAsync(text: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteConstructorDate(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>);
            inst fn WriteConstructorDateAsync(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(71) fn WriteEndArray();
            virtual(13) fn WriteEndArrayAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(12) fn WriteEndAsync_CancellationToken1(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteEndAsync";
            virtual(7) fn WriteEndAsync_JsonToken_CancellationToken0(token: crate::Newtonsoft::Json::JsonToken, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteEndAsync";
            virtual(73) fn WriteEndConstructor();
            virtual(14) fn WriteEndConstructorAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteEndInternalAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(69) fn WriteEndObject();
            virtual(15) fn WriteEndObjectAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(76) fn WriteEnd_0() = "WriteEnd";
            inst fn WriteEnd_JsonContainerType1(_cordl_type: crate::Newtonsoft::Json::JsonContainerType) = "WriteEnd";
            virtual(78) fn WriteEnd_JsonToken2(token: crate::Newtonsoft::Json::JsonToken) = "WriteEnd";
            virtual(79) fn WriteIndent();
            virtual(8) fn WriteIndentAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(81) fn WriteIndentSpace();
            virtual(10) fn WriteIndentSpaceAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(82) fn WriteNull();
            virtual(16) fn WriteNullAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(17) fn WritePropertyNameAsync_CancellationToken0(name: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WritePropertyNameAsync";
            virtual(18) fn WritePropertyNameAsync__cordl_bool_CancellationToken1(name: __il::Gc<__il::Il2CppString>, escape: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WritePropertyNameAsync";
            virtual(74) fn WritePropertyName_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = "WritePropertyName";
            virtual(75) fn WritePropertyName__cordl_bool1(name: __il::Gc<__il::Il2CppString>, escape: bool) = "WritePropertyName";
            virtual(84) fn WriteRaw(json: __il::Gc<__il::Il2CppString>);
            virtual(11) fn WriteRawAsync(json: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(85) fn WriteRawValue(json: __il::Gc<__il::Il2CppString>);
            virtual(21) fn WriteRawValueAsync(json: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(70) fn WriteStartArray();
            virtual(19) fn WriteStartArrayAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(72) fn WriteStartConstructor(name: __il::Gc<__il::Il2CppString>);
            virtual(22) fn WriteStartConstructorAsync(name: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(68) fn WriteStartObject();
            virtual(23) fn WriteStartObjectAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteTokenAsync_JsonReader_CancellationToken0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteTokenAsync";
            inst fn WriteTokenAsync_JsonReader__cordl_bool_CancellationToken1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, writeChildren: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteTokenAsync";
            virtual(24) fn WriteTokenAsync_JsonReader__cordl_bool__cordl_bool__cordl_bool_CancellationToken4(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, writeChildren: bool, writeDateConstructorAsDate: bool, writeComments: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteTokenAsync";
            inst fn WriteTokenAsync_JsonToken_CancellationToken2(token: crate::Newtonsoft::Json::JsonToken, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteTokenAsync";
            inst fn WriteTokenAsync_JsonToken_Il2CppObject_CancellationToken3(token: crate::Newtonsoft::Json::JsonToken, value: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteTokenAsync";
            inst fn WriteTokenSyncReadingAsync(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteToken_JsonReader0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) = "WriteToken";
            inst fn WriteToken_JsonReader__cordl_bool1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, writeChildren: bool) = "WriteToken";
            virtual(77) fn WriteToken_JsonReader__cordl_bool__cordl_bool__cordl_bool4(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, writeChildren: bool, writeDateConstructorAsDate: bool, writeComments: bool) = "WriteToken";
            inst fn WriteToken_JsonToken3(token: crate::Newtonsoft::Json::JsonToken) = "WriteToken";
            inst fn WriteToken_JsonToken_Il2CppObject2(token: crate::Newtonsoft::Json::JsonToken, value: __il::Gc<__il::Il2CppObject>) = "WriteToken";
            virtual(83) fn WriteUndefined();
            virtual(63) fn WriteUndefinedAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(34) fn WriteValueAsync_DateTimeOffset_CancellationToken9(value: crate::System::DateTimeOffset, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(32) fn WriteValueAsync_DateTime_CancellationToken7(value: crate::System::DateTime, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(36) fn WriteValueAsync_Decimal_CancellationToken11(value: crate::System::Decimal, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(42) fn WriteValueAsync_Guid_CancellationToken17(value: crate::System::Guid, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(29) fn WriteValueAsync_Il2CppArray_CancellationToken4(value: __il::Gc<__il::Il2CppArray<u8>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(30) fn WriteValueAsync_Il2CppChar_CancellationToken5(value: __il::Il2CppChar, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(48) fn WriteValueAsync_Il2CppObject_CancellationToken23(value: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(53) fn WriteValueAsync_Il2CppString_CancellationToken28(value: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            static fn WriteValueAsync_JsonWriter_PrimitiveTypeCode_Il2CppObject_CancellationToken38(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, typeCode: crate::Newtonsoft::Json::Utilities::PrimitiveTypeCode, value: __il::Gc<__il::Il2CppObject>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(26) fn WriteValueAsync_Nullable_1_CancellationToken1(value: crate::System::Nullable_1<bool>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(35) fn WriteValueAsync_Nullable_1_CancellationToken10(value: crate::System::Nullable_1<crate::System::DateTimeOffset>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(37) fn WriteValueAsync_Nullable_1_CancellationToken12(value: crate::System::Nullable_1<crate::System::Decimal>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(39) fn WriteValueAsync_Nullable_1_CancellationToken14(value: crate::System::Nullable_1<f64>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(41) fn WriteValueAsync_Nullable_1_CancellationToken16(value: crate::System::Nullable_1<f32>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(43) fn WriteValueAsync_Nullable_1_CancellationToken18(value: crate::System::Nullable_1<crate::System::Guid>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(45) fn WriteValueAsync_Nullable_1_CancellationToken20(value: crate::System::Nullable_1<i32>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(47) fn WriteValueAsync_Nullable_1_CancellationToken22(value: crate::System::Nullable_1<i64>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(50) fn WriteValueAsync_Nullable_1_CancellationToken25(value: crate::System::Nullable_1<i8>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(52) fn WriteValueAsync_Nullable_1_CancellationToken27(value: crate::System::Nullable_1<i16>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(28) fn WriteValueAsync_Nullable_1_CancellationToken3(value: crate::System::Nullable_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(55) fn WriteValueAsync_Nullable_1_CancellationToken30(value: crate::System::Nullable_1<crate::System::TimeSpan>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(57) fn WriteValueAsync_Nullable_1_CancellationToken32(value: crate::System::Nullable_1<u32>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(59) fn WriteValueAsync_Nullable_1_CancellationToken34(value: crate::System::Nullable_1<u64>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(62) fn WriteValueAsync_Nullable_1_CancellationToken37(value: crate::System::Nullable_1<u16>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(31) fn WriteValueAsync_Nullable_1_CancellationToken6(value: crate::System::Nullable_1<__il::Il2CppChar>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(33) fn WriteValueAsync_Nullable_1_CancellationToken8(value: crate::System::Nullable_1<crate::System::DateTime>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(54) fn WriteValueAsync_TimeSpan_CancellationToken29(value: crate::System::TimeSpan, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(60) fn WriteValueAsync_Uri_CancellationToken35(value: __il::Gc<crate::System::Uri>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(25) fn WriteValueAsync__cordl_bool_CancellationToken0(value: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(40) fn WriteValueAsync_f32_CancellationToken15(value: f32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(38) fn WriteValueAsync_f64_CancellationToken13(value: f64, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(51) fn WriteValueAsync_i16_CancellationToken26(value: i16, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(44) fn WriteValueAsync_i32_CancellationToken19(value: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(46) fn WriteValueAsync_i64_CancellationToken21(value: i64, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(49) fn WriteValueAsync_i8_CancellationToken24(value: i8, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(61) fn WriteValueAsync_u16_CancellationToken36(value: u16, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(56) fn WriteValueAsync_u32_CancellationToken31(value: u32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(58) fn WriteValueAsync_u64_CancellationToken33(value: u64, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(27) fn WriteValueAsync_u8_CancellationToken2(value: u8, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteValueAsync";
            virtual(80) fn WriteValueDelimiter();
            virtual(9) fn WriteValueDelimiterAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(100) fn WriteValue_DateTime14(value: crate::System::DateTime) = "WriteValue";
            virtual(101) fn WriteValue_DateTimeOffset15(value: crate::System::DateTimeOffset) = "WriteValue";
            virtual(99) fn WriteValue_Decimal13(value: crate::System::Decimal) = "WriteValue";
            virtual(102) fn WriteValue_Guid16(value: crate::System::Guid) = "WriteValue";
            virtual(121) fn WriteValue_Il2CppArray35(value: __il::Gc<__il::Il2CppArray<u8>>) = "WriteValue";
            virtual(96) fn WriteValue_Il2CppChar10(value: __il::Il2CppChar) = "WriteValue";
            virtual(123) fn WriteValue_Il2CppObject37(value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(86) fn WriteValue_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = "WriteValue";
            static fn WriteValue_JsonWriter_PrimitiveTypeCode_Il2CppObject38(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, typeCode: crate::Newtonsoft::Json::Utilities::PrimitiveTypeCode, value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(104) fn WriteValue_Nullable_1_18(value: crate::System::Nullable_1<i32>) = "WriteValue";
            virtual(105) fn WriteValue_Nullable_1_19(value: crate::System::Nullable_1<u32>) = "WriteValue";
            virtual(106) fn WriteValue_Nullable_1_20(value: crate::System::Nullable_1<i64>) = "WriteValue";
            virtual(107) fn WriteValue_Nullable_1_21(value: crate::System::Nullable_1<u64>) = "WriteValue";
            virtual(108) fn WriteValue_Nullable_1_22(value: crate::System::Nullable_1<f32>) = "WriteValue";
            virtual(109) fn WriteValue_Nullable_1_23(value: crate::System::Nullable_1<f64>) = "WriteValue";
            virtual(110) fn WriteValue_Nullable_1_24(value: crate::System::Nullable_1<bool>) = "WriteValue";
            virtual(111) fn WriteValue_Nullable_1_25(value: crate::System::Nullable_1<i16>) = "WriteValue";
            virtual(112) fn WriteValue_Nullable_1_26(value: crate::System::Nullable_1<u16>) = "WriteValue";
            virtual(113) fn WriteValue_Nullable_1_27(value: crate::System::Nullable_1<__il::Il2CppChar>) = "WriteValue";
            virtual(114) fn WriteValue_Nullable_1_28(value: crate::System::Nullable_1<u8>) = "WriteValue";
            virtual(115) fn WriteValue_Nullable_1_29(value: crate::System::Nullable_1<i8>) = "WriteValue";
            virtual(116) fn WriteValue_Nullable_1_30(value: crate::System::Nullable_1<crate::System::Decimal>) = "WriteValue";
            virtual(117) fn WriteValue_Nullable_1_31(value: crate::System::Nullable_1<crate::System::DateTime>) = "WriteValue";
            virtual(118) fn WriteValue_Nullable_1_32(value: crate::System::Nullable_1<crate::System::DateTimeOffset>) = "WriteValue";
            virtual(119) fn WriteValue_Nullable_1_33(value: crate::System::Nullable_1<crate::System::Guid>) = "WriteValue";
            virtual(120) fn WriteValue_Nullable_1_34(value: crate::System::Nullable_1<crate::System::TimeSpan>) = "WriteValue";
            virtual(103) fn WriteValue_TimeSpan17(value: crate::System::TimeSpan) = "WriteValue";
            virtual(122) fn WriteValue_Uri36(value: __il::Gc<crate::System::Uri>) = "WriteValue";
            virtual(93) fn WriteValue__cordl_bool7(value: bool) = "WriteValue";
            virtual(91) fn WriteValue_f32_5(value: f32) = "WriteValue";
            virtual(92) fn WriteValue_f64_6(value: f64) = "WriteValue";
            virtual(94) fn WriteValue_i16_8(value: i16) = "WriteValue";
            virtual(87) fn WriteValue_i32_1(value: i32) = "WriteValue";
            virtual(89) fn WriteValue_i64_3(value: i64) = "WriteValue";
            virtual(98) fn WriteValue_i8_12(value: i8) = "WriteValue";
            virtual(95) fn WriteValue_u16_9(value: u16) = "WriteValue";
            virtual(88) fn WriteValue_u32_2(value: u32) = "WriteValue";
            virtual(90) fn WriteValue_u64_4(value: u64) = "WriteValue";
            virtual(97) fn WriteValue_u8_11(value: u8) = "WriteValue";
            virtual(125) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            virtual(64) fn WriteWhitespaceAsync(ws: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _InternalWriteEndAsync_g__AwaitEnd_11_2(task: __il::Gc<crate::System::Threading::Tasks::Task>, LevelsToComplete: i32, CancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "<InternalWriteEndAsync>g__AwaitEnd|11_2";
            inst fn _InternalWriteEndAsync_g__AwaitIndent_11_1(task: __il::Gc<crate::System::Threading::Tasks::Task>, LevelsToComplete: i32, token: crate::Newtonsoft::Json::JsonToken, CancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "<InternalWriteEndAsync>g__AwaitIndent|11_1";
            inst fn _InternalWriteEndAsync_g__AwaitProperty_11_0(task: __il::Gc<crate::System::Threading::Tasks::Task>, LevelsToComplete: i32, token: crate::Newtonsoft::Json::JsonToken, CancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "<InternalWriteEndAsync>g__AwaitProperty|11_0";
            inst fn _InternalWriteEndAsync_g__AwaitRemaining_11_3(LevelsToComplete: i32, CancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "<InternalWriteEndAsync>g__AwaitRemaining|11_3";
            inst fn _ctor() = ".ctor";
            inst fn get_AutoCompleteOnClose() -> bool;
            inst fn get_CloseOutput() -> bool;
            inst fn get_ContainerPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Culture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_DateFormatHandling() -> crate::Newtonsoft::Json::DateFormatHandling;
            inst fn get_DateFormatString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DateTimeZoneHandling() -> crate::Newtonsoft::Json::DateTimeZoneHandling;
            inst fn get_FloatFormatHandling() -> crate::Newtonsoft::Json::FloatFormatHandling;
            inst fn get_Formatting() -> crate::Newtonsoft::Json::Formatting;
            inst fn get_Path() -> __il::Gc<__il::Il2CppString>;
            inst fn get_StringEscapeHandling() -> crate::Newtonsoft::Json::StringEscapeHandling;
            inst fn get_Top() -> i32;
            inst fn get_WriteState() -> crate::Newtonsoft::Json::WriteState;
            inst fn set_AutoCompleteOnClose(value: bool);
            inst fn set_CloseOutput(value: bool);
            inst fn set_Culture(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn set_DateFormatHandling(value: crate::Newtonsoft::Json::DateFormatHandling);
            inst fn set_DateFormatString(value: __il::Gc<__il::Il2CppString>);
            inst fn set_DateTimeZoneHandling(value: crate::Newtonsoft::Json::DateTimeZoneHandling);
            inst fn set_FloatFormatHandling(value: crate::Newtonsoft::Json::FloatFormatHandling);
            inst fn set_Formatting(value: crate::Newtonsoft::Json::Formatting);
            inst fn set_StringEscapeHandling(value: crate::Newtonsoft::Json::StringEscapeHandling);
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonWriter+State")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonWriter/State")]
    enum JsonWriter_State: i32 {
        Array = 5i32,
        ArrayStart = 4i32,
        Closed = 8i32,
        Constructor = 7i32,
        ConstructorStart = 6i32,
        Error = 9i32,
        Object = 3i32,
        ObjectStart = 2i32,
        Property = 1i32,
        Start = 0i32,
    }
}
#[cfg(
    feature = "cordl_class_Newtonsoft+Json+JsonWriter+__InternalWriteEndAsync_g__AwaitEnd_11_2_d"
)]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonWriter/<<InternalWriteEndAsync>g__AwaitEnd|11_2>d", feature = "Newtonsoft+Json+JsonWriter+__InternalWriteEndAsync_g__AwaitEnd_11_2_d")]
    struct JsonWriter___InternalWriteEndAsync_g__AwaitEnd_11_2_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder,
            pub task: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub __4__this: __il::Gc<crate::Newtonsoft::Json::JsonWriter>,
            pub LevelsToComplete: i32,
            pub CancellationToken: crate::System::Threading::CancellationToken,
            pub __u__1: crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_ConfiguredTaskAwaiter,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
#[cfg(
    feature = "cordl_class_Newtonsoft+Json+JsonWriter+__InternalWriteEndAsync_g__AwaitIndent_11_1_d"
)]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonWriter/<<InternalWriteEndAsync>g__AwaitIndent|11_1>d", feature = "Newtonsoft+Json+JsonWriter+__InternalWriteEndAsync_g__AwaitIndent_11_1_d")]
    struct JsonWriter___InternalWriteEndAsync_g__AwaitIndent_11_1_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder,
            pub task: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub __4__this: __il::Gc<crate::Newtonsoft::Json::JsonWriter>,
            pub token: crate::Newtonsoft::Json::JsonToken,
            pub CancellationToken: crate::System::Threading::CancellationToken,
            pub LevelsToComplete: i32,
            pub __u__1: crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_ConfiguredTaskAwaiter,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
#[cfg(
    feature = "cordl_class_Newtonsoft+Json+JsonWriter+__InternalWriteEndAsync_g__AwaitProperty_11_0_d"
)]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonWriter/<<InternalWriteEndAsync>g__AwaitProperty|11_0>d", feature = "Newtonsoft+Json+JsonWriter+__InternalWriteEndAsync_g__AwaitProperty_11_0_d")]
    struct JsonWriter___InternalWriteEndAsync_g__AwaitProperty_11_0_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder,
            pub task: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub __4__this: __il::Gc<crate::Newtonsoft::Json::JsonWriter>,
            pub CancellationToken: crate::System::Threading::CancellationToken,
            pub token: crate::Newtonsoft::Json::JsonToken,
            pub LevelsToComplete: i32,
            pub __u__1: crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_ConfiguredTaskAwaiter,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
#[cfg(
    feature = "cordl_class_Newtonsoft+Json+JsonWriter+__InternalWriteEndAsync_g__AwaitRemaining_11_3_d"
)]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonWriter/<<InternalWriteEndAsync>g__AwaitRemaining|11_3>d", feature = "Newtonsoft+Json+JsonWriter+__InternalWriteEndAsync_g__AwaitRemaining_11_3_d")]
    struct JsonWriter___InternalWriteEndAsync_g__AwaitRemaining_11_3_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder,
            pub __4__this: __il::Gc<crate::Newtonsoft::Json::JsonWriter>,
            pub CancellationToken: crate::System::Threading::CancellationToken,
            pub LevelsToComplete: i32,
            pub _token_5__2: crate::Newtonsoft::Json::JsonToken,
            pub __u__1: crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_ConfiguredTaskAwaiter,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
