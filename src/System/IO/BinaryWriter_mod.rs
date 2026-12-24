use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+BinaryWriter")]
cordl_type! {
    #[il2cpp("System.IO", "BinaryWriter", feature = "System+IO+BinaryWriter")]
    class BinaryWriter: __il::Il2CppObject {
        implements {
            crate::System::IAsyncDisposable,
            crate::System::IDisposable,
        }
        fields {
            pub OutStream: __il::Gc<crate::System::IO::Stream>,
            pub _buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _encoding: __il::Gc<crate::System::Text::Encoding>,
            pub _encoder: __il::Gc<crate::System::Text::Encoder>,
            pub _leaveOpen: bool,
            pub _largeByteBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _maxChars: i32,
        }
        methods {
            virtual(6) fn Close();
            virtual(9) fn DisposeAsync() -> crate::System::Threading::Tasks::ValueTask;
            inst fn Dispose_1() = "Dispose";
            virtual(7) fn Dispose__cordl_bool0(disposing: bool) = "Dispose";
            virtual(8) fn Flush();
            ctor fn New_0();
            ctor fn New_Stream1(output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_Stream_Encoding2(output: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_Stream_Encoding__cordl_bool3(output: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, leaveOpen: bool);
            inst fn Write7BitEncodedInt(value: i32);
            virtual(13) fn Write_Il2CppArray3(buffer: __il::Gc<__il::Il2CppArray<u8>>) = "Write";
            virtual(16) fn Write_Il2CppArray6(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = "Write";
            virtual(14) fn Write_Il2CppArray_i32_i32_4(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) = "Write";
            virtual(15) fn Write_Il2CppChar5(ch: __il::Il2CppChar) = "Write";
            virtual(25) fn Write_Il2CppString15(value: __il::Gc<__il::Il2CppString>) = "Write";
            virtual(10) fn Write__cordl_bool0(value: bool) = "Write";
            virtual(24) fn Write_f32_14(value: f32) = "Write";
            virtual(17) fn Write_f64_7(value: f64) = "Write";
            virtual(18) fn Write_i16_8(value: i16) = "Write";
            virtual(20) fn Write_i32_10(value: i32) = "Write";
            virtual(22) fn Write_i64_12(value: i64) = "Write";
            virtual(12) fn Write_i8_2(value: i8) = "Write";
            virtual(19) fn Write_u16_9(value: u16) = "Write";
            virtual(21) fn Write_u32_11(value: u32) = "Write";
            virtual(23) fn Write_u64_13(value: u64) = "Write";
            virtual(11) fn Write_u8_1(value: u8) = "Write";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Stream1(output: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_Stream_Encoding2(output: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_Stream_Encoding__cordl_bool3(output: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, leaveOpen: bool) = ".ctor";
        }
    }
}
