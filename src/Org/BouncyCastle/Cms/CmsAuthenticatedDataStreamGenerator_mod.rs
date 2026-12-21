use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsAuthenticatedDataStreamGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsAuthenticatedDataStreamGenerator", feature = "Org+BouncyCastle+Cms+CmsAuthenticatedDataStreamGenerator")]
    class CmsAuthenticatedDataStreamGenerator: crate::Org::BouncyCastle::Cms::CmsAuthenticatedGenerator {
        fields {
            pub _bufferSize: i32,
            pub _berEncodeRecipientSet: bool,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Cms+CmsAuthenticatedDataStreamGenerator+CmsAuthenticatedDataOutputStream")]
            pub CmsAuthenticatedDataOutputStream = crate::Org::BouncyCastle::Cms::CmsAuthenticatedDataStreamGenerator_CmsAuthenticatedDataOutputStream;
        }
        methods {
            ctor fn New_0();
            ctor fn New_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn Open_AlgorithmIdentifier_ICipherParameters_Asn1EncodableVector1(outStr: __il::Gc<crate::System::IO::Stream>, macAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, cipherParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, recipientInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_Il2CppString2(outStr: __il::Gc<crate::System::IO::Stream>, encryptionOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_Il2CppString_CipherKeyGenerator0(outStr: __il::Gc<crate::System::IO::Stream>, macOid: __il::Gc<__il::Il2CppString>, keyGen: __il::Gc<crate::Org::BouncyCastle::Crypto::CipherKeyGenerator>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_Il2CppString_i32_3(outStr: __il::Gc<crate::System::IO::Stream>, encryptionOid: __il::Gc<__il::Il2CppString>, keySize: i32) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn SetBerEncodeRecipients(berEncodeRecipientSet: bool);
            inst fn SetBufferSize(bufferSize: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Cms+CmsAuthenticatedDataStreamGenerator+CmsAuthenticatedDataOutputStream"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsAuthenticatedDataStreamGenerator/CmsAuthenticatedDataOutputStream", feature = "Org+BouncyCastle+Cms+CmsAuthenticatedDataStreamGenerator+CmsAuthenticatedDataOutputStream")]
    class CmsAuthenticatedDataStreamGenerator_CmsAuthenticatedDataOutputStream: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub macStream: __il::Gc<crate::System::IO::Stream>,
            pub mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
            pub cGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>,
            pub authGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>,
            pub eiGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>,
        }
        methods {
            virtual(21) fn Close();
            ctor fn New(macStream: __il::Gc<crate::System::IO::Stream>, mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, cGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, authGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, eiGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>);
            virtual(38) fn Write(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor(macStream: __il::Gc<crate::System::IO::Stream>, mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, cGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, authGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, eiGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>) = ".ctor";
        }
    }
}
