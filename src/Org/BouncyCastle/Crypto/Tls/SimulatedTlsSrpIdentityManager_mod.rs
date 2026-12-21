use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SimulatedTlsSrpIdentityManager")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SimulatedTlsSrpIdentityManager", feature = "Org+BouncyCastle+Crypto+Tls+SimulatedTlsSrpIdentityManager")]
    class SimulatedTlsSrpIdentityManager: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsSrpIdentityManager,
        }
        fields {
            pub mGroup: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>,
            pub mVerifierGenerator: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::Srp::Srp6VerifierGenerator>,
            pub mMac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
        }
        methods {
            virtual(5) fn GetLoginParameters(identity: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpLoginParameters>;
            static fn GetRfc5054Default(group: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>, seedKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SimulatedTlsSrpIdentityManager>;
            ctor fn New(group: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>, verifierGenerator: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::Srp::Srp6VerifierGenerator>, mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>);
            inst fn _ctor(group: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>, verifierGenerator: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::Srp::Srp6VerifierGenerator>, mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>) = ".ctor";
        }
    }
}
