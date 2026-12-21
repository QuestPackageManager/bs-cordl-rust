use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+SignerInfoGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "SignerInfoGenerator", feature = "Org+BouncyCastle+Cms+SignerInfoGenerator")]
    class SignerInfoGenerator: __il::Il2CppObject {
        fields {
            pub certificate: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>,
            pub contentSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>,
            pub sigId: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>,
            pub signedGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>,
            pub unsignedGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>,
            pub isDirectSignature: bool,
        }
        methods {
            ctor fn New_CmsAttributeTableGenerator_CmsAttributeTableGenerator2(sigId: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, contentSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, signedGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsignedGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>);
            ctor fn New_SignerIdentifier_ISignatureFactory0(sigId: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, signerFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>);
            ctor fn New__cordl_bool1(sigId: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, signerFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, isDirectSignature: bool);
            inst fn _ctor_CmsAttributeTableGenerator_CmsAttributeTableGenerator2(sigId: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, contentSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, signedGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsignedGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>) = ".ctor";
            inst fn _ctor_SignerIdentifier_ISignatureFactory0(sigId: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, signerFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>) = ".ctor";
            inst fn _ctor__cordl_bool1(sigId: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, signerFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, isDirectSignature: bool) = ".ctor";
            inst fn setAssociatedCertificate(certificate: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
        }
    }
}
