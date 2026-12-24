use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+BinaryReader")]
cordl_type! {
    #[il2cpp("System.IO", "BinaryReader", feature = "System+IO+BinaryReader")]
    class BinaryReader: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_stream: __il::Gc<crate::System::IO::Stream>,
            pub m_buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_decoder: __il::Gc<crate::System::Text::Decoder>,
            pub m_charBytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_singleChar: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub m_charBuffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub m_maxCharsSize: i32,
            pub m_2BytesPerChar: bool,
            pub m_isMemoryStream: bool,
            pub m_leaveOpen: bool,
        }
        methods {
            virtual(6) fn Close();
            inst fn Dispose_1() = "Dispose";
            virtual(7) fn Dispose__cordl_bool0(disposing: bool) = "Dispose";
            virtual(26) fn FillBuffer(numBytes: i32);
            inst fn InternalReadChars(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32;
            inst fn InternalReadOneChar() -> i32;
            ctor fn New_Encoding1(input: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_Encoding__cordl_bool2(input: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, leaveOpen: bool);
            ctor fn New_Stream0(input: __il::Gc<crate::System::IO::Stream>);
            inst fn Read7BitEncodedInt() -> i32;
            virtual(9) fn ReadBoolean() -> bool;
            virtual(10) fn ReadByte() -> u8;
            virtual(25) fn ReadBytes(count: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn ReadChar() -> __il::Il2CppChar;
            virtual(23) fn ReadChars(count: i32) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            virtual(21) fn ReadDecimal() -> crate::System::Decimal;
            virtual(20) fn ReadDouble() -> f64;
            virtual(13) fn ReadInt16() -> i16;
            virtual(15) fn ReadInt32() -> i32;
            virtual(17) fn ReadInt64() -> i64;
            virtual(11) fn ReadSByte() -> i8;
            virtual(19) fn ReadSingle() -> f32;
            virtual(22) fn ReadString() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn ReadUInt16() -> u16;
            virtual(16) fn ReadUInt32() -> u32;
            virtual(18) fn ReadUInt64() -> u64;
            virtual(8) fn Read_0() -> i32 = "Read";
            virtual(24) fn Read_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32 = "Read";
            inst fn _ctor_Encoding1(input: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_Encoding__cordl_bool2(input: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, leaveOpen: bool) = ".ctor";
            inst fn _ctor_Stream0(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            virtual(5) fn get_BaseStream() -> __il::Gc<crate::System::IO::Stream>;
        }
    }
}
