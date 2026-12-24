use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlStreamNodeWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlStreamNodeWriter", feature = "System+Xml+XmlStreamNodeWriter")]
    class XmlStreamNodeWriter: crate::System::Xml::XmlNodeWriter, contract = XmlStreamNodeWriter_Methods {
        fields {
            pub stream: __il::Gc<crate::System::IO::Stream>,
            pub buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub offset: i32,
            pub ownsStream: bool,
            pub encoding: __il::Gc<crate::System::Text::Encoding>,
        }
        methods {
            inst fn Advance(count: i32);
            virtual(5) fn Close();
            inst fn EnsureByte();
            virtual(4) fn Flush();
            virtual(47) fn FlushBuffer();
            inst fn GetBuffer(count: i32, offset: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn SetOutput(stream: __il::Gc<crate::System::IO::Stream>, ownsStream: bool, encoding: __il::Gc<crate::System::Text::Encoding>);
            inst fn UnsafeGetUTF8Chars(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32;
            inst fn UnsafeGetUTF8Length(chars: __il::Gc<__il::Il2CppObject>, charCount: i32) -> i32;
            inst fn UnsafeGetUnicodeChars(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32;
            inst fn UnsafeWriteBytes(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32);
            inst fn UnsafeWriteUTF8Chars(chars: __il::Gc<__il::Il2CppObject>, charCount: i32);
            inst fn UnsafeWriteUnicodeChars(chars: __il::Gc<__il::Il2CppObject>, charCount: i32);
            inst fn WriteByte_Il2CppChar1(ch: __il::Il2CppChar) = "WriteByte";
            inst fn WriteByte_u8_0(b: u8) = "WriteByte";
            inst fn WriteBytes_Il2CppArray_i32_i32_2(byteBuffer: __il::Gc<__il::Il2CppArray<u8>>, byteOffset: i32, byteCount: i32) = "WriteBytes";
            inst fn WriteBytes_Il2CppChar_Il2CppChar1(ch1: __il::Il2CppChar, ch2: __il::Il2CppChar) = "WriteBytes";
            inst fn WriteBytes_u8_u8_0(b1: u8, b2: u8) = "WriteBytes";
            inst fn WriteUTF8Char(ch: i32);
            inst fn WriteUTF8Chars_Il2CppArray_i32_i32_0(chars: __il::Gc<__il::Il2CppArray<u8>>, charOffset: i32, charCount: i32) = "WriteUTF8Chars";
            inst fn WriteUTF8Chars_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "WriteUTF8Chars";
            inst fn _ctor() = ".ctor";
            inst fn get_BufferOffset() -> i32;
            inst fn get_Position() -> i32;
            inst fn get_StreamBuffer() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
