use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+GM+GMNamedCurves")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.GM", "GMNamedCurves", feature = "Org+BouncyCastle+Asn1+GM+GMNamedCurves")]
    class GMNamedCurves: __il::Il2CppObject {
        types {
            #[cfg(feature = "Org+BouncyCastle+Asn1+GM+GMNamedCurves+SM2P256V1Holder")]
            pub SM2P256V1Holder = crate::Org::BouncyCastle::Asn1::GM::GMNamedCurves_SM2P256V1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+GM+GMNamedCurves+WapiP192V1Holder")]
            pub WapiP192V1Holder = crate::Org::BouncyCastle::Asn1::GM::GMNamedCurves_WapiP192V1Holder;
        }
        methods {
            static fn ConfigureBasepoint(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, encoding: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECPoint>;
            static fn ConfigureCurve(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            static fn DefineCurve(name: __il::Gc<__il::Il2CppString>, oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, holder: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder>);
            static fn FromHex(hex: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn GetByName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            static fn GetByOid(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            static fn GetName(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetOid(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Names() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+GM+GMNamedCurves+SM2P256V1Holder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.GM", "GMNamedCurves/SM2P256V1Holder", feature = "Org+BouncyCastle+Asn1+GM+GMNamedCurves+SM2P256V1Holder")]
    class GMNamedCurves_SM2P256V1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+GM+GMNamedCurves+WapiP192V1Holder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.GM", "GMNamedCurves/WapiP192V1Holder", feature = "Org+BouncyCastle+Asn1+GM+GMNamedCurves+WapiP192V1Holder")]
    class GMNamedCurves_WapiP192V1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
