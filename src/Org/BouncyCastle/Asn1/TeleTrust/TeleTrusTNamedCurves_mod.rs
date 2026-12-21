use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves")]
    class TeleTrusTNamedCurves: __il::Il2CppObject {
        types {
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP160r1Holder")]
            pub BrainpoolP160r1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP160r1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP160t1Holder")]
            pub BrainpoolP160t1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP160t1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP192r1Holder")]
            pub BrainpoolP192r1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP192r1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP192t1Holder")]
            pub BrainpoolP192t1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP192t1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP224r1Holder")]
            pub BrainpoolP224r1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP224r1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP224t1Holder")]
            pub BrainpoolP224t1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP224t1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP256r1Holder")]
            pub BrainpoolP256r1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP256r1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP256t1Holder")]
            pub BrainpoolP256t1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP256t1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP320r1Holder")]
            pub BrainpoolP320r1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP320r1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP320t1Holder")]
            pub BrainpoolP320t1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP320t1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP384r1Holder")]
            pub BrainpoolP384r1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP384r1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP384t1Holder")]
            pub BrainpoolP384t1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP384t1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP512r1Holder")]
            pub BrainpoolP512r1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP512r1Holder;
            #[cfg(feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP512t1Holder")]
            pub BrainpoolP512t1Holder = crate::Org::BouncyCastle::Asn1::TeleTrust::TeleTrusTNamedCurves_BrainpoolP512t1Holder;
        }
        methods {
            static fn ConfigureBasepoint(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, encoding: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECPoint>;
            static fn ConfigureCurve(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            static fn DefineCurve(name: __il::Gc<__il::Il2CppString>, oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, holder: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder>);
            static fn FromHex(hex: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn GetByName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            static fn GetByOid(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            static fn GetName(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetOid_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier> = "GetOid";
            static fn GetOid_i16__cordl_bool1(curvesize: i16, twisted: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier> = "GetOid";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Names() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP160r1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP160r1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP160r1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP160r1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP160t1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP160t1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP160t1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP160t1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP192r1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP192r1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP192r1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP192r1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP192t1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP192t1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP192t1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP192t1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP224r1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP224r1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP224r1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP224r1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP224t1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP224t1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP224t1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP224t1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP256r1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP256r1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP256r1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP256r1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP256t1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP256t1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP256t1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP256t1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP320r1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP320r1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP320r1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP320r1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP320t1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP320t1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP320t1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP320t1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP384r1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP384r1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP384r1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP384r1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP384t1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP384t1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP384t1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP384t1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP512r1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP512r1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP512r1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP512r1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP512t1Holder"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.TeleTrust", "TeleTrusTNamedCurves/BrainpoolP512t1Holder", feature = "Org+BouncyCastle+Asn1+TeleTrust+TeleTrusTNamedCurves+BrainpoolP512t1Holder")]
    class TeleTrusTNamedCurves_BrainpoolP512t1Holder: crate::Org::BouncyCastle::Asn1::X9::X9ECParametersHolder {
        methods {
            virtual(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
