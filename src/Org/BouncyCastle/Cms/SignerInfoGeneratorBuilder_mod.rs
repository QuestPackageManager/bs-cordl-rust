use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+SignerInfoGeneratorBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "SignerInfoGeneratorBuilder", feature = "Org+BouncyCastle+Cms+SignerInfoGeneratorBuilder")]
    class SignerInfoGeneratorBuilder: __il::Il2CppObject {
        fields {
            pub directSignature: bool,
            pub signedGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>,
            pub unsignedGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>,
        }
        methods {
            inst fn Build_Il2CppArray1(signerFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, subjectKeyIdentifier: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInfoGenerator> = "Build";
            inst fn Build_X509Certificate0(contentSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, certificate: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInfoGenerator> = "Build";
            inst fn CreateGenerator(contentSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, sigId: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInfoGenerator>;
            ctor fn New();
            inst fn SetDirectSignature(hasNoSignedAttributes: bool) -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInfoGeneratorBuilder>;
            inst fn WithSignedAttributeGenerator(signedGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>) -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInfoGeneratorBuilder>;
            inst fn WithUnsignedAttributeGenerator(unsignedGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>) -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInfoGeneratorBuilder>;
            inst fn _ctor() = ".ctor";
        }
    }
}
