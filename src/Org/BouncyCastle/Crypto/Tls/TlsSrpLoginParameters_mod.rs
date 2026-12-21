use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsSrpLoginParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsSrpLoginParameters", feature = "Org+BouncyCastle+Crypto+Tls+TlsSrpLoginParameters")]
    class TlsSrpLoginParameters: __il::Il2CppObject {
        fields {
            pub mGroup: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>,
            pub mVerifier: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub mSalt: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New(group: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>, verifier: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, salt: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(group: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>, verifier: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, salt: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(4) fn get_Group() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>;
            virtual(5) fn get_Salt() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(6) fn get_Verifier() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
