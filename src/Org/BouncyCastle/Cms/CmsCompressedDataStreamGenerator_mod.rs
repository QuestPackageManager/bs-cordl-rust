use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsCompressedDataStreamGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsCompressedDataStreamGenerator", feature = "Org+BouncyCastle+Cms+CmsCompressedDataStreamGenerator")]
    class CmsCompressedDataStreamGenerator: __il::Il2CppObject {
        fields {
            pub _bufferSize: i32,
        }
        consts {
            ZLib: &'static str = "1.2.840.113549.1.9.16.3.8";
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Cms+CmsCompressedDataStreamGenerator+CmsCompressedOutputStream")]
            pub CmsCompressedOutputStream = crate::Org::BouncyCastle::Cms::CmsCompressedDataStreamGenerator_CmsCompressedOutputStream;
        }
        methods {
            ctor fn New();
            inst fn Open_Il2CppString1(outStream: __il::Gc<crate::System::IO::Stream>, contentOID: __il::Gc<__il::Il2CppString>, compressionOID: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_Stream_Il2CppString0(outStream: __il::Gc<crate::System::IO::Stream>, compressionOID: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn SetBufferSize(bufferSize: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Cms+CmsCompressedDataStreamGenerator+CmsCompressedOutputStream"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsCompressedDataStreamGenerator/CmsCompressedOutputStream", feature = "Org+BouncyCastle+Cms+CmsCompressedDataStreamGenerator+CmsCompressedOutputStream")]
    class CmsCompressedDataStreamGenerator_CmsCompressedOutputStream: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub _out: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZOutputStream>,
            pub _sGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>,
            pub _cGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>,
            pub _eiGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>,
        }
        methods {
            virtual(21) fn Close();
            ctor fn New(outStream: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZOutputStream>, sGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, cGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, eiGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>);
            virtual(38) fn Write(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor(outStream: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZOutputStream>, sGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, cGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, eiGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>) = ".ctor";
        }
    }
}
