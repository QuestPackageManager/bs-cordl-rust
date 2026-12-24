use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+EncodingStreamWrapper")]
cordl_type! {
    #[il2cpp("System.Xml", "EncodingStreamWrapper", feature = "System+Xml+EncodingStreamWrapper")]
    class EncodingStreamWrapper: crate::System::IO::Stream {
        fields {
            pub encodingCode: crate::System::Xml::EncodingStreamWrapper_SupportedEncoding,
            pub encoding: __il::Gc<crate::System::Text::Encoding>,
            pub enc: __il::Gc<crate::System::Text::Encoder>,
            pub dec: __il::Gc<crate::System::Text::Decoder>,
            pub isReading: bool,
            pub stream: __il::Gc<crate::System::IO::Stream>,
            pub chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub bytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub byteOffset: i32,
            pub byteCount: i32,
            pub byteBuffer: __il::Gc<__il::Il2CppArray<u8>>,
        }
        types {
            #[cfg(feature = "System+Xml+EncodingStreamWrapper+SupportedEncoding")]
            pub SupportedEncoding = crate::System::Xml::EncodingStreamWrapper_SupportedEncoding;
        }
        methods {
            static fn CheckUTF8DeclarationEncoding(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, e: crate::System::Xml::EncodingStreamWrapper_SupportedEncoding, expectedEnc: crate::System::Xml::EncodingStreamWrapper_SupportedEncoding);
            inst fn CleanupCharBreak();
            virtual(21) fn Close();
            static fn Compare(key: __il::Gc<__il::Il2CppArray<u8>>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> bool;
            static fn CompareCaseInsensitive(key: __il::Gc<__il::Il2CppArray<u8>>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> bool;
            inst fn EnsureBuffers();
            inst fn EnsureByteBuffer();
            inst fn FillBuffer(count: i32);
            virtual(23) fn Flush();
            static fn GetEncoding(e: crate::System::Xml::EncodingStreamWrapper_SupportedEncoding) -> __il::Gc<crate::System::Text::Encoding>;
            static fn GetEncodingName(enc: crate::System::Xml::EncodingStreamWrapper_SupportedEncoding) -> __il::Gc<__il::Il2CppString>;
            static fn GetSupportedEncoding(encoding: __il::Gc<crate::System::Text::Encoding>) -> crate::System::Xml::EncodingStreamWrapper_SupportedEncoding;
            static fn IsWhitespace(ch: u8) -> bool;
            ctor fn New_Stream_Encoding0(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New__cordl_bool1(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, emitBOM: bool);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            inst fn ReadBOMEncoding__cordl_bool0(notOutOfBand: bool) -> crate::System::Xml::EncodingStreamWrapper_SupportedEncoding = "ReadBOMEncoding";
            static fn ReadBOMEncoding_u8_u8_u8_u8__cordl_bool_ByRefMut1(b1: u8, b2: u8, b3: u8, b4: u8, notOutOfBand: bool, preserve: __il::ByRefMut<i32>) -> crate::System::Xml::EncodingStreamWrapper_SupportedEncoding = "ReadBOMEncoding";
            virtual(37) fn ReadByte() -> i32;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            inst fn SetReadDocumentEncoding(e: crate::System::Xml::EncodingStreamWrapper_SupportedEncoding);
            static fn ThrowEncodingMismatch_EncodingStreamWrapper_SupportedEncoding0(declEnc: __il::Gc<__il::Il2CppString>, enc: crate::System::Xml::EncodingStreamWrapper_SupportedEncoding) = "ThrowEncodingMismatch";
            static fn ThrowEncodingMismatch_Il2CppString1(declEnc: __il::Gc<__il::Il2CppString>, docEnc: __il::Gc<__il::Il2CppString>) = "ThrowEncodingMismatch";
            static fn ThrowExpectedEncodingMismatch(expEnc: crate::System::Xml::EncodingStreamWrapper_SupportedEncoding, actualEnc: crate::System::Xml::EncodingStreamWrapper_SupportedEncoding);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor_Stream_Encoding0(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor__cordl_bool1(stream: __il::Gc<crate::System::IO::Stream>, encoding: __il::Gc<crate::System::Text::Encoding>, emitBOM: bool) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(10) fn get_CanTimeout() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(15) fn get_ReadTimeout() -> i32;
            virtual(17) fn get_WriteTimeout() -> i32;
            virtual(14) fn set_Position(value: i64);
            virtual(16) fn set_ReadTimeout(value: i32);
            virtual(18) fn set_WriteTimeout(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+EncodingStreamWrapper+SupportedEncoding")]
cordl_type! {
    #[il2cpp("System.Xml", "EncodingStreamWrapper/SupportedEncoding")]
    enum EncodingStreamWrapper_SupportedEncoding: i32 {
        None = 3i32,
        UTF16BE = 2i32,
        UTF16LE = 1i32,
        UTF8 = 0i32,
    }
}
