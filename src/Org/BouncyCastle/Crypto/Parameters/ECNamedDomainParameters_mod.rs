use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ECNamedDomainParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ECNamedDomainParameters", feature = "Org+BouncyCastle+Crypto+Parameters+ECNamedDomainParameters")]
    class ECNamedDomainParameters: crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters {
        fields {
            pub name: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
        }
        methods {
            ctor fn New_ECCurve_ECPoint_BigInteger2(name: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_ECCurve_ECPoint_BigInteger_BigInteger3(name: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_ECCurve_ECPoint_BigInteger_BigInteger_Il2CppArray4(name: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, seed: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_ECDomainParameters0(name: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, dp: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>);
            ctor fn New_X9ECParameters1(name: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, x9: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>);
            inst fn _ctor_ECCurve_ECPoint_BigInteger2(name: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_ECCurve_ECPoint_BigInteger_BigInteger3(name: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_ECCurve_ECPoint_BigInteger_BigInteger_Il2CppArray4(name: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, g: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, seed: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_ECDomainParameters0(name: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, dp: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>) = ".ctor";
            inst fn _ctor_X9ECParameters1(name: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, x9: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>) = ".ctor";
            inst fn get_Name() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
