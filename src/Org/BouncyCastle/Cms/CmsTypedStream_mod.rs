use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsTypedStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsTypedStream", feature = "Org+BouncyCastle+Cms+CmsTypedStream")]
    class CmsTypedStream: __il::Il2CppObject {
        fields {
            pub _oid: __il::Gc<__il::Il2CppString>,
            pub _in: __il::Gc<crate::System::IO::Stream>,
        }
        consts {
            BufferSize: i32 = 32768i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Cms+CmsTypedStream+FullReaderStream")]
            pub FullReaderStream = crate::Org::BouncyCastle::Cms::CmsTypedStream_FullReaderStream;
        }
        methods {
            inst fn Drain();
            ctor fn New_Il2CppString_Stream1(oid: __il::Gc<__il::Il2CppString>, inStream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_Il2CppString_Stream_i32_2(oid: __il::Gc<__il::Il2CppString>, inStream: __il::Gc<crate::System::IO::Stream>, bufSize: i32);
            ctor fn New_Stream0(inStream: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_Il2CppString_Stream1(oid: __il::Gc<__il::Il2CppString>, inStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_Il2CppString_Stream_i32_2(oid: __il::Gc<__il::Il2CppString>, inStream: __il::Gc<crate::System::IO::Stream>, bufSize: i32) = ".ctor";
            inst fn _ctor_Stream0(inStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_ContentStream() -> __il::Gc<crate::System::IO::Stream>;
            inst fn get_ContentType() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsTypedStream+FullReaderStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsTypedStream/FullReaderStream", feature = "Org+BouncyCastle+Cms+CmsTypedStream+FullReaderStream")]
    class CmsTypedStream_FullReaderStream: crate::Org::BouncyCastle::Utilities::IO::FilterStream {
        methods {
            ctor fn New(input: __il::Gc<crate::System::IO::Stream>);
            virtual(35) fn Read(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> i32;
            inst fn _ctor(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
