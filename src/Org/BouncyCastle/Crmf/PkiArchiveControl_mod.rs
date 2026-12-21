use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+PkiArchiveControl")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "PkiArchiveControl", feature = "Org+BouncyCastle+Crmf+PkiArchiveControl")]
    class PkiArchiveControl: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crmf::IControl,
        }
        fields {
            pub pkiArchiveOptions: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PkiArchiveOptions>,
        }
        methods {
            inst fn GetEnvelopedData() -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsEnvelopedData>;
            ctor fn New(pkiArchiveOptions: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PkiArchiveOptions>);
            inst fn _ctor(pkiArchiveOptions: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PkiArchiveOptions>) = ".ctor";
            inst fn get_ArchiveType() -> i32;
            inst fn get_EnvelopedData() -> bool;
            inst fn get_Type() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
