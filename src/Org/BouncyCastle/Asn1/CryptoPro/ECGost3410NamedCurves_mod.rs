use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+CryptoPro+ECGost3410NamedCurves")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.CryptoPro", "ECGost3410NamedCurves", feature = "Org+BouncyCastle+Asn1+CryptoPro+ECGost3410NamedCurves")]
    class ECGost3410NamedCurves: __il::Il2CppObject {
        methods {
            static fn ConfigureBasepoint(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn ConfigureCurve(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            static fn GetByName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>;
            static fn GetByNameX9(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            static fn GetByOid(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>;
            static fn GetByOidX9(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            static fn GetName(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetOid(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Names() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
