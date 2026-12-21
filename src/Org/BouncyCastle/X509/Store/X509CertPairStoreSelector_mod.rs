use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Store+X509CertPairStoreSelector")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Store", "X509CertPairStoreSelector", feature = "Org+BouncyCastle+X509+Store+X509CertPairStoreSelector")]
    class X509CertPairStoreSelector: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::X509::Store::IX509Selector,
            crate::System::ICloneable,
        }
        fields {
            pub certPair: __il::Gc<crate::Org::BouncyCastle::X509::X509CertificatePair>,
            pub forwardSelector: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector>,
            pub reverseSelector: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            static fn CloneSelector(s: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector>;
            inst fn Match(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_0();
            ctor fn New_X509CertPairStoreSelector1(o: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertPairStoreSelector>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_X509CertPairStoreSelector1(o: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertPairStoreSelector>) = ".ctor";
            inst fn get_CertPair() -> __il::Gc<crate::Org::BouncyCastle::X509::X509CertificatePair>;
            inst fn get_ForwardSelector() -> __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector>;
            inst fn get_ReverseSelector() -> __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector>;
            inst fn set_CertPair(value: __il::Gc<crate::Org::BouncyCastle::X509::X509CertificatePair>);
            inst fn set_ForwardSelector(value: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector>);
            inst fn set_ReverseSelector(value: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector>);
        }
    }
}
