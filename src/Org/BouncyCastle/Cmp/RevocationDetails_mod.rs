use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cmp+RevocationDetails")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cmp", "RevocationDetails", feature = "Org+BouncyCastle+Cmp+RevocationDetails")]
    class RevocationDetails: __il::Il2CppObject {
        fields {
            pub revDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::RevDetails>,
        }
        methods {
            ctor fn New(revDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::RevDetails>);
            inst fn ToASN1Structure() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::RevDetails>;
            inst fn _ctor(revDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::RevDetails>) = ".ctor";
            inst fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Subject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
        }
    }
}
