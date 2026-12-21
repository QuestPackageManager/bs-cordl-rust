use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsEnvelopedDataStreamGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsEnvelopedDataStreamGenerator", feature = "Org+BouncyCastle+Cms+CmsEnvelopedDataStreamGenerator")]
    class CmsEnvelopedDataStreamGenerator: crate::Org::BouncyCastle::Cms::CmsEnvelopedGenerator {
        fields {
            pub _originatorInfo: __il::Gc<__il::Il2CppObject>,
            pub _unprotectedAttributes: __il::Gc<__il::Il2CppObject>,
            pub _bufferSize: i32,
            pub _berEncodeRecipientSet: bool,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Cms+CmsEnvelopedDataStreamGenerator+CmsEnvelopedDataOutputStream")]
            pub CmsEnvelopedDataOutputStream = crate::Org::BouncyCastle::Cms::CmsEnvelopedDataStreamGenerator_CmsEnvelopedDataOutputStream;
        }
        methods {
            ctor fn New_0();
            ctor fn New_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn Open_AlgorithmIdentifier_ICipherParameters_Asn1EncodableVector1(outStream: __il::Gc<crate::System::IO::Stream>, encAlgID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, cipherParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, recipientInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_Il2CppString2(outStream: __il::Gc<crate::System::IO::Stream>, encryptionOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_Il2CppString_CipherKeyGenerator0(outStream: __il::Gc<crate::System::IO::Stream>, encryptionOid: __il::Gc<__il::Il2CppString>, keyGen: __il::Gc<crate::Org::BouncyCastle::Crypto::CipherKeyGenerator>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_Il2CppString_i32_3(outStream: __il::Gc<crate::System::IO::Stream>, encryptionOid: __il::Gc<__il::Il2CppString>, keySize: i32) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn SetBerEncodeRecipients(berEncodeRecipientSet: bool);
            inst fn SetBufferSize(bufferSize: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Cms+CmsEnvelopedDataStreamGenerator+CmsEnvelopedDataOutputStream"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsEnvelopedDataStreamGenerator/CmsEnvelopedDataOutputStream", feature = "Org+BouncyCastle+Cms+CmsEnvelopedDataStreamGenerator+CmsEnvelopedDataOutputStream")]
    class CmsEnvelopedDataStreamGenerator_CmsEnvelopedDataOutputStream: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub _outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsEnvelopedGenerator>,
            pub _out: __il::Gc<crate::Org::BouncyCastle::Crypto::IO::CipherStream>,
            pub _cGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>,
            pub _envGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>,
            pub _eiGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>,
        }
        methods {
            virtual(21) fn Close();
            ctor fn New(outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsEnvelopedGenerator>, outStream: __il::Gc<crate::Org::BouncyCastle::Crypto::IO::CipherStream>, cGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, envGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, eiGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>);
            virtual(38) fn Write(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor(outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsEnvelopedGenerator>, outStream: __il::Gc<crate::Org::BouncyCastle::Crypto::IO::CipherStream>, cGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, envGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, eiGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>) = ".ctor";
        }
    }
}
