use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ECGost3410Parameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ECGost3410Parameters", feature = "Org+BouncyCastle+Crypto+Parameters+ECGost3410Parameters")]
    class ECGost3410Parameters: crate::Org::BouncyCastle::Crypto::Parameters::ECNamedDomainParameters {
        fields {
            pub _publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub _digestParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub _encryptionParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
        }
        methods {
            ctor fn New_ECDomainParameters1(dp: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digestParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, encryptionParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_ECNamedDomainParameters0(dp: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECNamedDomainParameters>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digestParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, encryptionParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            inst fn _ctor_ECDomainParameters1(dp: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digestParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, encryptionParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_ECNamedDomainParameters0(dp: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECNamedDomainParameters>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digestParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, encryptionParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn get_DigestParamSet() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_EncryptionParamSet() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_PublicKeyParamSet() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
