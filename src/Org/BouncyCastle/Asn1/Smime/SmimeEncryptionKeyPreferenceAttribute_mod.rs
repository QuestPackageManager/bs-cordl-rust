use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Smime+SmimeEncryptionKeyPreferenceAttribute")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Smime", "SmimeEncryptionKeyPreferenceAttribute", feature = "Org+BouncyCastle+Asn1+Smime+SmimeEncryptionKeyPreferenceAttribute")]
    class SmimeEncryptionKeyPreferenceAttribute: crate::Org::BouncyCastle::Asn1::X509::AttributeX509 {
        methods {
            ctor fn New_Asn1OctetString2(sKeyID: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_IssuerAndSerialNumber0(issAndSer: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>);
            ctor fn New_RecipientKeyIdentifier1(rKeyID: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientKeyIdentifier>);
            inst fn _ctor_Asn1OctetString2(sKeyID: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_IssuerAndSerialNumber0(issAndSer: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>) = ".ctor";
            inst fn _ctor_RecipientKeyIdentifier1(rKeyID: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientKeyIdentifier>) = ".ctor";
        }
    }
}
