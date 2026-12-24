use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JToken")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JToken", feature = "Newtonsoft+Json+Linq+JToken")]
    class JToken: __il::Il2CppObject, contract = JToken_Methods {
        implements {
            crate::Newtonsoft::Json::IJsonLineInfo,
            crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>,
            crate::System::Collections::IEnumerable,
            crate::System::Dynamic::IDynamicMetaObjectProvider,
            crate::System::ICloneable,
        }
        fields {
            pub _parent: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>,
            pub _previous: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>,
            pub _next: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>,
            pub _annotations: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Linq+JToken+LineInfoAnnotation")]
            pub LineInfoAnnotation = crate::Newtonsoft::Json::Linq::JToken_LineInfoAnnotation;
        }
        methods {
            inst fn AddAfterSelf(content: __il::Gc<__il::Il2CppObject>);
            inst fn AddAnnotation(annotation: __il::Gc<__il::Il2CppObject>);
            inst fn AddBeforeSelf(content: __il::Gc<__il::Il2CppObject>);
            inst fn AfterSelf() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn Ancestors() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn AncestorsAndSelf() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            inst fn Annotation_0<T>() -> T = "Annotation";
            inst fn Annotation_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "Annotation";
            inst fn Annotations_0<T>() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>> = "Annotations";
            inst fn Annotations_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>> = "Annotations";
            inst fn BeforeSelf() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            virtual(22) fn Children_0() -> crate::Newtonsoft::Json::Linq::JEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>> = "Children";
            inst fn Children_1<T>() -> crate::Newtonsoft::Json::Linq::JEnumerable_1<T> = "Children";
            abstract(13) fn CloneToken(settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn CopyAnnotations(target: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, source: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn CreateReader() -> __il::Gc<crate::Newtonsoft::Json::JsonReader>;
            inst fn DeepClone_0() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "DeepClone";
            inst fn DeepClone_JsonCloneSettings1(settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "DeepClone";
            abstract(14) fn DeepEquals_JToken0(node: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool = "DeepEquals";
            static fn DeepEquals_JToken1(t1: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, t2: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool = "DeepEquals";
            static fn EnsureValue(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JValue>;
            static fn FromObjectInternal(o: __il::Gc<__il::Il2CppObject>, jsonSerializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            static fn FromObject_Il2CppObject0(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "FromObject";
            static fn FromObject_JsonSerializer1(o: __il::Gc<__il::Il2CppObject>, jsonSerializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "FromObject";
            inst fn GetAncestors(_cordl_self: bool) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            abstract(25) fn GetDeepHashCode() -> i32;
            virtual(26) fn GetMetaObject(parameter: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            static fn GetType(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> __il::Gc<__il::Il2CppString>;
            static fn LoadAsync_CancellationToken0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "LoadAsync";
            static fn LoadAsync_JsonLoadSettings_CancellationToken1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "LoadAsync";
            static fn Load_JsonLoadSettings0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "Load";
            static fn Load_JsonReader1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "Load";
            ctor fn New();
            inst fn Newtonsoft_Json_IJsonLineInfo_HasLineInfo() -> bool = "Newtonsoft.Json.IJsonLineInfo.HasLineInfo";
            inst fn Newtonsoft_Json_IJsonLineInfo_get_LineNumber() -> i32 = "Newtonsoft.Json.IJsonLineInfo.get_LineNumber";
            inst fn Newtonsoft_Json_IJsonLineInfo_get_LinePosition() -> i32 = "Newtonsoft.Json.IJsonLineInfo.get_LinePosition";
            inst fn Newtonsoft_Json_Linq_IJEnumerable_Newtonsoft_Json_Linq_JToken__get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::IJEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "Newtonsoft.Json.Linq.IJEnumerable<Newtonsoft.Json.Linq.JToken>.get_Item";
            static fn Parse_Il2CppString0(json: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "Parse";
            static fn Parse_JsonLoadSettings1(json: __il::Gc<__il::Il2CppString>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "Parse";
            static fn ReadFromAsync_CancellationToken0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "ReadFromAsync";
            static fn ReadFromAsync_JsonLoadSettings_CancellationToken1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "ReadFromAsync";
            static fn ReadFrom_JsonLoadSettings1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "ReadFrom";
            static fn ReadFrom_JsonReader0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "ReadFrom";
            inst fn Remove();
            inst fn RemoveAnnotations_0<T>() = "RemoveAnnotations";
            inst fn RemoveAnnotations_Type1(_cordl_type: __il::Gc<crate::System::Type>) = "RemoveAnnotations";
            inst fn Replace(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn SelectToken_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "SelectToken";
            inst fn SelectToken_JsonSelectSettings2(path: __il::Gc<__il::Il2CppString>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "SelectToken";
            inst fn SelectToken__cordl_bool1(path: __il::Gc<__il::Il2CppString>, errorWhenNoMatch: bool) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "SelectToken";
            inst fn SelectTokens_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "SelectTokens";
            inst fn SelectTokens_JsonSelectSettings2(path: __il::Gc<__il::Il2CppString>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "SelectTokens";
            inst fn SelectTokens__cordl_bool1(path: __il::Gc<__il::Il2CppString>, errorWhenNoMatch: bool) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "SelectTokens";
            inst fn SetLineInfo_IJsonLineInfo_JsonLoadSettings0(lineInfo: __il::Gc<crate::Newtonsoft::Json::IJsonLineInfo>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonLoadSettings>) = "SetLineInfo";
            inst fn SetLineInfo_i32_i32_1(lineNumber: i32, linePosition: i32) = "SetLineInfo";
            inst fn System_Collections_Generic_IEnumerable_Newtonsoft_Json_Linq_JToken__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "System.Collections.Generic.IEnumerable<Newtonsoft.Json.Linq.JToken>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Dynamic_IDynamicMetaObjectProvider_GetMetaObject(parameter: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "System.Dynamic.IDynamicMetaObjectProvider.GetMetaObject";
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            static fn ToBigInteger(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Numerics::BigInteger;
            static fn ToBigIntegerNullable(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<crate::System::Numerics::BigInteger>;
            inst fn ToObject_0<T>() -> T = "ToObject";
            inst fn ToObject_JsonSerializer2<T>(jsonSerializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> T = "ToObject";
            inst fn ToObject_Type1(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            inst fn ToObject_Type_JsonSerializer3(objectType: __il::Gc<crate::System::Type>, jsonSerializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Formatting_Il2CppArray1(formatting: crate::Newtonsoft::Json::Formatting, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ValidateToken(o: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, validTypes: __il::Gc<__il::Il2CppArray<crate::Newtonsoft::Json::Linq::JTokenType>>, nullable: bool) -> bool;
            virtual(19) fn Value<T>(key: __il::Gc<__il::Il2CppObject>) -> T;
            virtual(23) fn Values<T>() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            abstract(24) fn WriteTo(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>);
            virtual(12) fn WriteToAsync_CancellationToken_Il2CppArray0(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, cancellationToken: crate::System::Threading::CancellationToken, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteToAsync";
            inst fn WriteToAsync_Il2CppArray1(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteToAsync";
            inst fn _ctor() = ".ctor";
            static fn get_EqualityComparer() -> __il::Gc<crate::Newtonsoft::Json::Linq::JTokenEqualityComparer>;
            virtual(20) fn get_First() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            abstract(16) fn get_HasValues() -> bool;
            virtual(17) fn get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            virtual(21) fn get_Last() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn get_Next() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn get_Parent() -> __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>;
            inst fn get_Path() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Previous() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn get_Root() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            abstract(15) fn get_Type() -> crate::Newtonsoft::Json::Linq::JTokenType;
            static fn op_Explicit_JToken0(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool = "op_Explicit";
            static fn op_Explicit_JToken1(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::DateTimeOffset = "op_Explicit";
            static fn op_Explicit_JToken10(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i16 = "op_Explicit";
            static fn op_Explicit_JToken11(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> u16 = "op_Explicit";
            static fn op_Explicit_JToken12(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> __il::Il2CppChar = "op_Explicit";
            static fn op_Explicit_JToken13(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> u8 = "op_Explicit";
            static fn op_Explicit_JToken14(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i8 = "op_Explicit";
            static fn op_Explicit_JToken15(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<i32> = "op_Explicit";
            static fn op_Explicit_JToken16(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<i16> = "op_Explicit";
            static fn op_Explicit_JToken17(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<u16> = "op_Explicit";
            static fn op_Explicit_JToken18(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<u8> = "op_Explicit";
            static fn op_Explicit_JToken19(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<i8> = "op_Explicit";
            static fn op_Explicit_JToken2(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<bool> = "op_Explicit";
            static fn op_Explicit_JToken20(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::DateTime = "op_Explicit";
            static fn op_Explicit_JToken21(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<i64> = "op_Explicit";
            static fn op_Explicit_JToken22(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<f32> = "op_Explicit";
            static fn op_Explicit_JToken23(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Decimal = "op_Explicit";
            static fn op_Explicit_JToken24(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<u32> = "op_Explicit";
            static fn op_Explicit_JToken25(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<u64> = "op_Explicit";
            static fn op_Explicit_JToken26(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> f64 = "op_Explicit";
            static fn op_Explicit_JToken27(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> f32 = "op_Explicit";
            static fn op_Explicit_JToken28(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> __il::Gc<__il::Il2CppString> = "op_Explicit";
            static fn op_Explicit_JToken29(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> u32 = "op_Explicit";
            static fn op_Explicit_JToken3(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i64 = "op_Explicit";
            static fn op_Explicit_JToken30(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> u64 = "op_Explicit";
            static fn op_Explicit_JToken31(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> __il::Gc<__il::Il2CppArray<u8>> = "op_Explicit";
            static fn op_Explicit_JToken32(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Guid = "op_Explicit";
            static fn op_Explicit_JToken33(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<crate::System::Guid> = "op_Explicit";
            static fn op_Explicit_JToken34(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::TimeSpan = "op_Explicit";
            static fn op_Explicit_JToken35(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<crate::System::TimeSpan> = "op_Explicit";
            static fn op_Explicit_JToken36(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> __il::Gc<crate::System::Uri> = "op_Explicit";
            static fn op_Explicit_JToken4(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<crate::System::DateTime> = "op_Explicit";
            static fn op_Explicit_JToken5(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<crate::System::DateTimeOffset> = "op_Explicit";
            static fn op_Explicit_JToken6(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<crate::System::Decimal> = "op_Explicit";
            static fn op_Explicit_JToken7(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<f64> = "op_Explicit";
            static fn op_Explicit_JToken8(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> crate::System::Nullable_1<__il::Il2CppChar> = "op_Explicit";
            static fn op_Explicit_JToken9(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> i32 = "op_Explicit";
            static fn op_Implicit_DateTime16(value: crate::System::DateTime) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_DateTimeOffset1(value: crate::System::DateTimeOffset) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Decimal19(value: crate::System::Decimal) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Guid33(value: crate::System::Guid) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Il2CppArray29(value: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Il2CppString26(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_10(value: crate::System::Nullable_1<crate::System::Decimal>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_11(value: crate::System::Nullable_1<f64>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_15(value: crate::System::Nullable_1<i32>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_17(value: crate::System::Nullable_1<i64>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_18(value: crate::System::Nullable_1<f32>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_20(value: crate::System::Nullable_1<i16>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_21(value: crate::System::Nullable_1<u16>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_22(value: crate::System::Nullable_1<u32>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_23(value: crate::System::Nullable_1<u64>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_3(value: crate::System::Nullable_1<u8>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_32(value: crate::System::Nullable_1<crate::System::TimeSpan>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_34(value: crate::System::Nullable_1<crate::System::Guid>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_5(value: crate::System::Nullable_1<i8>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_6(value: crate::System::Nullable_1<bool>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_8(value: crate::System::Nullable_1<crate::System::DateTime>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Nullable_1_9(value: crate::System::Nullable_1<crate::System::DateTimeOffset>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_TimeSpan31(value: crate::System::TimeSpan) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_Uri30(value: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit__cordl_bool0(value: bool) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_f32_25(value: f32) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_f64_24(value: f64) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_i16_12(value: i16) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_i32_14(value: i32) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_i64_7(value: i64) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_i8_4(value: i8) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_u16_13(value: u16) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_u32_27(value: u32) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_u64_28(value: u64) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            static fn op_Implicit_u8_2(value: u8) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken> = "op_Implicit";
            virtual(18) fn set_Item(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn set_Next(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn set_Parent(value: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>);
            inst fn set_Previous(value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JToken+LineInfoAnnotation")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JToken/LineInfoAnnotation", feature = "Newtonsoft+Json+Linq+JToken+LineInfoAnnotation")]
    class JToken_LineInfoAnnotation: __il::Il2CppObject {
        fields {
            pub LineNumber: i32,
            pub LinePosition: i32,
        }
        methods {
            ctor fn New(lineNumber: i32, linePosition: i32);
            inst fn _ctor(lineNumber: i32, linePosition: i32) = ".ctor";
        }
    }
}
