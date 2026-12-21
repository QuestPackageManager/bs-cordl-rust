use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+PkiArchiveControlBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "PkiArchiveControlBuilder", feature = "Org+BouncyCastle+Crmf+PkiArchiveControlBuilder")]
    class PkiArchiveControlBuilder: __il::Il2CppObject {
        fields {
            pub envGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsEnvelopedDataGenerator>,
            pub keyContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessableByteArray>,
        }
        methods {
            inst fn AddRecipientGenerator(recipientGen: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInfoGenerator>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::PkiArchiveControlBuilder>;
            inst fn Build(contentEncryptor: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherBuilderWithKey>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::PkiArchiveControl>;
            ctor fn New(privateKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>, generalName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            inst fn _ctor(privateKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>, generalName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
        }
    }
}
