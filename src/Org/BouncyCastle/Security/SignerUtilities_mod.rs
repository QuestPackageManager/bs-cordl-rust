use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+SignerUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "SignerUtilities", feature = "Org+BouncyCastle+Security+SignerUtilities")]
    class SignerUtilities: __il::Il2CppObject {
        methods {
            static fn GetDefaultX509Parameters_DerObjectIdentifier0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "GetDefaultX509Parameters";
            static fn GetDefaultX509Parameters_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "GetDefaultX509Parameters";
            static fn GetEncodingName(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetObjectIdentifier(mechanism: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            static fn GetPssX509Parameters(digestName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            static fn GetSigner_DerObjectIdentifier0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner> = "GetSigner";
            static fn GetSigner_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner> = "GetSigner";
            static fn InitSigner_DerObjectIdentifier0(algorithmOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, forSigning: bool, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner> = "InitSigner";
            static fn InitSigner_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>, forSigning: bool, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner> = "InitSigner";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Algorithms() -> __il::Gc<crate::System::Collections::ICollection>;
        }
    }
}
