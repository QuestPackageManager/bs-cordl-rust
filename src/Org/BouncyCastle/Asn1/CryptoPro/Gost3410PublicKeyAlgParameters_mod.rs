use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+CryptoPro+Gost3410PublicKeyAlgParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.CryptoPro", "Gost3410PublicKeyAlgParameters", feature = "Org+BouncyCastle+Asn1+CryptoPro+Gost3410PublicKeyAlgParameters")]
    class Gost3410PublicKeyAlgParameters: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub digestParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub encryptionParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::CryptoPro::Gost3410PublicKeyAlgParameters> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::CryptoPro::Gost3410PublicKeyAlgParameters> = "GetInstance";
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_DerObjectIdentifier0(publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digestParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_DerObjectIdentifier_DerObjectIdentifier_DerObjectIdentifier1(publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digestParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, encryptionParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_DerObjectIdentifier0(publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digestParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_DerObjectIdentifier_DerObjectIdentifier1(publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digestParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, encryptionParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn get_DigestParamSet() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_EncryptionParamSet() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_PublicKeyParamSet() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
