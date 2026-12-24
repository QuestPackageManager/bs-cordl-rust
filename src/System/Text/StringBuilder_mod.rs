use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+StringBuilder")]
cordl_type! {
    #[il2cpp("System.Text", "StringBuilder", feature = "System+Text+StringBuilder")]
    class StringBuilder: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_ChunkChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub m_ChunkPrevious: __il::Gc<crate::System::Text::StringBuilder>,
            pub m_ChunkLength: i32,
            pub m_ChunkOffset: i32,
            pub m_MaxCapacity: i32,
        }
        methods {
            inst fn AppendCore(value: __il::Gc<crate::System::Text::StringBuilder>, startIndex: i32, count: i32) -> __il::Gc<crate::System::Text::StringBuilder>;
            inst fn AppendFormatHelper(provider: __il::Gc<crate::System::IFormatProvider>, format: __il::Gc<__il::Il2CppString>, args: crate::System::ParamsArray) -> __il::Gc<crate::System::Text::StringBuilder>;
            inst fn AppendFormat_IFormatProvider_Il2CppString_Il2CppObject4(provider: __il::Gc<crate::System::IFormatProvider>, format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Text::StringBuilder> = "AppendFormat";
            inst fn AppendFormat_IFormatProvider_Il2CppString_Il2CppObject_Il2CppObject_Il2CppObject5(provider: __il::Gc<crate::System::IFormatProvider>, format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Text::StringBuilder> = "AppendFormat";
            inst fn AppendFormat_Il2CppString_Il2CppArray3(format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::System::Text::StringBuilder> = "AppendFormat";
            inst fn AppendFormat_Il2CppString_Il2CppObject0(format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Text::StringBuilder> = "AppendFormat";
            inst fn AppendFormat_Il2CppString_Il2CppObject_Il2CppObject1(format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Text::StringBuilder> = "AppendFormat";
            inst fn AppendFormat_Il2CppString_Il2CppObject_Il2CppObject_Il2CppObject2(format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Text::StringBuilder> = "AppendFormat";
            inst fn AppendHelper(value: __il::Gc<__il::Il2CppString>);
            inst fn AppendLine_0() -> __il::Gc<crate::System::Text::StringBuilder> = "AppendLine";
            inst fn AppendLine_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::StringBuilder> = "AppendLine";
            inst fn AppendSpanFormattable<T>(value: T) -> __il::Gc<crate::System::Text::StringBuilder>;
            inst fn Append_Il2CppArray14(value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_Il2CppArray_i32_i32_1(value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, charCount: i32) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_Il2CppChar6(value: __il::Il2CppChar) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_Il2CppChar_i32_0(value: __il::Il2CppChar, repeatCount: i32) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_Il2CppObject13(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_Il2CppObject_i32_16(value: __il::Gc<__il::Il2CppObject>, valueCount: i32) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_Il2CppString2(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_Il2CppString_i32_i32_3(value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_ReadOnlySpan_1_15(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_StringBuilder4(value: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append__cordl_bool5(value: bool) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_f64_10(value: f64) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_i32_8(value: i32) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_i64_9(value: i64) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_u32_11(value: u32) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_u64_12(value: u64) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Append_u8_7(value: u8) -> __il::Gc<crate::System::Text::StringBuilder> = "Append";
            inst fn Clear() -> __il::Gc<crate::System::Text::StringBuilder>;
            inst fn CopyTo(sourceIndex: i32, destination: crate::System::Span_1<__il::Il2CppChar>, count: i32);
            inst fn EnsureCapacity(capacity: i32) -> i32;
            inst fn ExpandByABlock(minBlockCharCount: i32);
            inst fn FindChunkForIndex(index: i32) -> __il::Gc<crate::System::Text::StringBuilder>;
            static fn FormatError();
            inst fn Insert_Il2CppChar2(index: i32, value: __il::Il2CppChar) -> __il::Gc<crate::System::Text::StringBuilder> = "Insert";
            inst fn Insert_Il2CppObject_i32_4(index: i32, value: __il::Gc<__il::Il2CppObject>, valueCount: i32) = "Insert";
            inst fn Insert_Il2CppString1(index: i32, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::StringBuilder> = "Insert";
            inst fn Insert_Il2CppString_i32_0(index: i32, value: __il::Gc<__il::Il2CppString>, count: i32) -> __il::Gc<crate::System::Text::StringBuilder> = "Insert";
            inst fn Insert_i32_3(index: i32, value: i32) -> __il::Gc<crate::System::Text::StringBuilder> = "Insert";
            inst fn MakeRoom(index: i32, count: i32, chunk: __il::ByRefMut<__il::Gc<crate::System::Text::StringBuilder>>, indexInChunk: __il::ByRefMut<i32>, doNotMoveFollowingChars: bool);
            ctor fn New_0();
            ctor fn New_Il2CppString2(value: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_i32_3(value: __il::Gc<__il::Il2CppString>, capacity: i32);
            ctor fn New_Il2CppString_i32_i32_i32_4(value: __il::Gc<__il::Il2CppString>, startIndex: i32, length: i32, capacity: i32);
            ctor fn New_SerializationInfo_StreamingContext6(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_StringBuilder7(from: __il::Gc<crate::System::Text::StringBuilder>);
            ctor fn New_i32_1(capacity: i32);
            ctor fn New_i32_i32_5(capacity: i32, maxCapacity: i32);
            ctor fn New_i32_i32_StringBuilder8(_cordl_size: i32, maxCapacity: i32, previousBlock: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn Next(chunk: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<crate::System::Text::StringBuilder>;
            inst fn Remove_ByRefMut_ByRefMut1(startIndex: i32, count: i32, chunk: __il::ByRefMut<__il::Gc<crate::System::Text::StringBuilder>>, indexInChunk: __il::ByRefMut<i32>) = "Remove";
            inst fn Remove_i32_i32_0(startIndex: i32, length: i32) -> __il::Gc<crate::System::Text::StringBuilder> = "Remove";
            inst fn ReplaceAllInChunk(replacements: __il::Gc<__il::Il2CppArray<i32>>, replacementsCount: i32, sourceChunk: __il::Gc<crate::System::Text::StringBuilder>, removeCount: i32, value: __il::Gc<__il::Il2CppString>);
            inst fn ReplaceInPlaceAtChunk(chunk: __il::ByRefMut<__il::Gc<crate::System::Text::StringBuilder>>, indexInChunk: __il::ByRefMut<i32>, value: __il::Gc<__il::Il2CppObject>, count: i32);
            inst fn Replace_Il2CppString_Il2CppString0(oldValue: __il::Gc<__il::Il2CppString>, newValue: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::StringBuilder> = "Replace";
            inst fn Replace_i32_i32_1(oldValue: __il::Gc<__il::Il2CppString>, newValue: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32) -> __il::Gc<crate::System::Text::StringBuilder> = "Replace";
            inst fn StartsWith(chunk: __il::Gc<crate::System::Text::StringBuilder>, indexInChunk: i32, count: i32, value: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            static fn ThreadSafeCopy_Il2CppArray_i32_Span_1_i32_1(source: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, sourceIndex: i32, destination: crate::System::Span_1<__il::Il2CppChar>, destinationIndex: i32, count: i32) = "ThreadSafeCopy";
            static fn ThreadSafeCopy_Il2CppObject_Il2CppArray_i32_0(sourcePtr: __il::Gc<__il::Il2CppObject>, destination: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, destinationIndex: i32, count: i32) = "ThreadSafeCopy";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_i32_i32_1(startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString2(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_i32_3(value: __il::Gc<__il::Il2CppString>, capacity: i32) = ".ctor";
            inst fn _ctor_Il2CppString_i32_i32_i32_4(value: __il::Gc<__il::Il2CppString>, startIndex: i32, length: i32, capacity: i32) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext6(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_StringBuilder7(from: __il::Gc<crate::System::Text::StringBuilder>) = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn _ctor_i32_i32_5(capacity: i32, maxCapacity: i32) = ".ctor";
            inst fn _ctor_i32_i32_StringBuilder8(_cordl_size: i32, maxCapacity: i32, previousBlock: __il::Gc<crate::System::Text::StringBuilder>) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Chars(index: i32) -> __il::Il2CppChar;
            inst fn get_Length() -> i32;
            inst fn get_MaxCapacity() -> i32;
            inst fn get_RemainingCurrentChunk() -> crate::System::Span_1<__il::Il2CppChar>;
            inst fn set_Capacity(value: i32);
            inst fn set_Chars(index: i32, value: __il::Il2CppChar);
            inst fn set_Length(value: i32);
        }
    }
}
