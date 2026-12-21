use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsSignedDataStreamGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsSignedDataStreamGenerator", feature = "Org+BouncyCastle+Cms+CmsSignedDataStreamGenerator")]
    class CmsSignedDataStreamGenerator: crate::Org::BouncyCastle::Cms::CmsSignedGenerator {
        fields {
            pub _signerInfs: __il::Gc<crate::System::Collections::IList>,
            pub _messageDigestOids: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub _messageDigests: __il::Gc<crate::System::Collections::IDictionary>,
            pub _messageHashes: __il::Gc<crate::System::Collections::IDictionary>,
            pub _messageDigestsLocked: bool,
            pub _bufferSize: i32,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Cms+CmsSignedDataStreamGenerator+CmsSignedDataOutputStream")]
            pub CmsSignedDataOutputStream = crate::Org::BouncyCastle::Cms::CmsSignedDataStreamGenerator_CmsSignedDataOutputStream;
            #[cfg(feature = "Org+BouncyCastle+Cms+CmsSignedDataStreamGenerator+DigestAndSignerInfoGeneratorHolder")]
            pub DigestAndSignerInfoGeneratorHolder = crate::Org::BouncyCastle::Cms::CmsSignedDataStreamGenerator_DigestAndSignerInfoGeneratorHolder;
            #[cfg(feature = "Org+BouncyCastle+Cms+CmsSignedDataStreamGenerator+SignerInfoGeneratorImpl")]
            pub SignerInfoGeneratorImpl = crate::Org::BouncyCastle::Cms::CmsSignedDataStreamGenerator_SignerInfoGeneratorImpl;
        }
        methods {
            inst fn AddDigests_IEnumerable1(digestOids: __il::Gc<crate::System::Collections::IEnumerable>) = "AddDigests";
            inst fn AddDigests_Il2CppArray0(digestOids: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = "AddDigests";
            virtual(6) fn AddSignerCallback(si: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>);
            inst fn AddSigner_Il2CppArray6(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, digestOid: __il::Gc<__il::Il2CppString>) = "AddSigner";
            inst fn AddSigner_Il2CppArray_AttributeTable_AttributeTable8(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, digestOid: __il::Gc<__il::Il2CppString>, signedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>, unsignedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) = "AddSigner";
            inst fn AddSigner_Il2CppArray_CmsAttributeTableGenerator_CmsAttributeTableGenerator9(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, digestOid: __il::Gc<__il::Il2CppString>, signedAttrGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsignedAttrGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>) = "AddSigner";
            inst fn AddSigner_Il2CppArray_Il2CppString7(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, encryptionOid: __il::Gc<__il::Il2CppString>, digestOid: __il::Gc<__il::Il2CppString>) = "AddSigner";
            inst fn AddSigner_Il2CppArray_Il2CppString_CmsAttributeTableGenerator_CmsAttributeTableGenerator10(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, encryptionOid: __il::Gc<__il::Il2CppString>, digestOid: __il::Gc<__il::Il2CppString>, signedAttrGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsignedAttrGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>) = "AddSigner";
            inst fn AddSigner_X509Certificate0(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, digestOid: __il::Gc<__il::Il2CppString>) = "AddSigner";
            inst fn AddSigner_X509Certificate_AttributeTable_AttributeTable2(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, digestOid: __il::Gc<__il::Il2CppString>, signedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>, unsignedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) = "AddSigner";
            inst fn AddSigner_X509Certificate_CmsAttributeTableGenerator_CmsAttributeTableGenerator4(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, digestOid: __il::Gc<__il::Il2CppString>, signedAttrGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsignedAttrGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>) = "AddSigner";
            inst fn AddSigner_X509Certificate_Il2CppString1(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, encryptionOid: __il::Gc<__il::Il2CppString>, digestOid: __il::Gc<__il::Il2CppString>) = "AddSigner";
            inst fn AddSigner_X509Certificate_Il2CppString_AttributeTable_AttributeTable3(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, encryptionOid: __il::Gc<__il::Il2CppString>, digestOid: __il::Gc<__il::Il2CppString>, signedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>, unsignedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) = "AddSigner";
            inst fn AddSigner_X509Certificate_Il2CppString_CmsAttributeTableGenerator_CmsAttributeTableGenerator5(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, encryptionOid: __il::Gc<__il::Il2CppString>, digestOid: __il::Gc<__il::Il2CppString>, signedAttrGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsignedAttrGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>) = "AddSigner";
            static fn AttachDigestsToOutputStream(digests: __il::Gc<crate::System::Collections::ICollection>, s: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream>;
            inst fn CalculateVersion(contentOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn CheckForVersion3(signerInfos: __il::Gc<crate::System::Collections::IList>) -> bool;
            inst fn ConfigureDigest(digestOid: __il::Gc<__il::Il2CppString>);
            inst fn DoAddSigner(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, signerIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, encryptionOid: __il::Gc<__il::Il2CppString>, digestOid: __il::Gc<__il::Il2CppString>, signedAttrGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsignedAttrGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>);
            inst fn Generate(outStream: __il::Gc<crate::System::IO::Stream>, eContentType: __il::Gc<__il::Il2CppString>, encapsulate: bool, dataOutputStream: __il::Gc<crate::System::IO::Stream>, content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>);
            static fn GetSafeOutputStream(s: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream>;
            static fn GetSafeTeeOutputStream(s1: __il::Gc<crate::System::IO::Stream>, s2: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New_0();
            ctor fn New_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn Open_Il2CppString__cordl_bool3(outStream: __il::Gc<crate::System::IO::Stream>, signedContentType: __il::Gc<__il::Il2CppString>, encapsulate: bool) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_Il2CppString__cordl_bool_Stream4(outStream: __il::Gc<crate::System::IO::Stream>, signedContentType: __il::Gc<__il::Il2CppString>, encapsulate: bool, dataOutputStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_Stream0(outStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open__cordl_bool1(outStream: __il::Gc<crate::System::IO::Stream>, encapsulate: bool) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open__cordl_bool_Stream2(outStream: __il::Gc<crate::System::IO::Stream>, encapsulate: bool, dataOutputStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn RegisterDigestOid(digestOid: __il::Gc<__il::Il2CppString>);
            inst fn SetBufferSize(bufferSize: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Cms+CmsSignedDataStreamGenerator+CmsSignedDataOutputStream"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsSignedDataStreamGenerator/CmsSignedDataOutputStream", feature = "Org+BouncyCastle+Cms+CmsSignedDataStreamGenerator+CmsSignedDataOutputStream")]
    class CmsSignedDataStreamGenerator_CmsSignedDataOutputStream: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedDataStreamGenerator>,
            pub _out: __il::Gc<crate::System::IO::Stream>,
            pub _contentOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub _sGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>,
            pub _sigGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>,
            pub _eiGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>,
        }
        methods {
            virtual(21) fn Close();
            inst fn DoClose();
            ctor fn New(outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedDataStreamGenerator>, outStream: __il::Gc<crate::System::IO::Stream>, contentOID: __il::Gc<__il::Il2CppString>, sGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, sigGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, eiGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>);
            virtual(38) fn Write(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            static fn WriteToGenerator(ag: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Generator>, ae: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            inst fn _ctor(outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedDataStreamGenerator>, outStream: __il::Gc<crate::System::IO::Stream>, contentOID: __il::Gc<__il::Il2CppString>, sGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, sigGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>, eiGen: __il::Gc<crate::Org::BouncyCastle::Asn1::BerSequenceGenerator>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Cms+CmsSignedDataStreamGenerator+DigestAndSignerInfoGeneratorHolder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsSignedDataStreamGenerator/DigestAndSignerInfoGeneratorHolder", feature = "Org+BouncyCastle+Cms+CmsSignedDataStreamGenerator+DigestAndSignerInfoGeneratorHolder")]
    class CmsSignedDataStreamGenerator_DigestAndSignerInfoGeneratorHolder: __il::Il2CppObject {
        fields {
            pub signerInf: __il::Gc<crate::Org::BouncyCastle::Cms::ISignerInfoGenerator>,
            pub digestOID: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(signerInf: __il::Gc<crate::Org::BouncyCastle::Cms::ISignerInfoGenerator>, digestOID: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(signerInf: __il::Gc<crate::Org::BouncyCastle::Cms::ISignerInfoGenerator>, digestOID: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_DigestAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Cms+CmsSignedDataStreamGenerator+SignerInfoGeneratorImpl"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsSignedDataStreamGenerator/SignerInfoGeneratorImpl", feature = "Org+BouncyCastle+Cms+CmsSignedDataStreamGenerator+SignerInfoGeneratorImpl")]
    class CmsSignedDataStreamGenerator_SignerInfoGeneratorImpl: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::ISignerInfoGenerator,
        }
        fields {
            pub outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedDataStreamGenerator>,
            pub _signerIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>,
            pub _digestOID: __il::Gc<__il::Il2CppString>,
            pub _encOID: __il::Gc<__il::Il2CppString>,
            pub _sAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>,
            pub _unsAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>,
            pub _encName: __il::Gc<__il::Il2CppString>,
            pub _sig: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>,
        }
        methods {
            inst fn Generate(contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digestAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, calculatedDigest: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerInfo>;
            ctor fn New(outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedDataStreamGenerator>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, signerIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, digestOID: __il::Gc<__il::Il2CppString>, encOID: __il::Gc<__il::Il2CppString>, sAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>);
            inst fn _ctor(outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedDataStreamGenerator>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, signerIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, digestOID: __il::Gc<__il::Il2CppString>, encOID: __il::Gc<__il::Il2CppString>, sAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>) = ".ctor";
        }
    }
}
