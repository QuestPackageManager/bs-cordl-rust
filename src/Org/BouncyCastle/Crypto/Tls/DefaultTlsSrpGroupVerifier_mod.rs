use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DefaultTlsSrpGroupVerifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DefaultTlsSrpGroupVerifier", feature = "Org+BouncyCastle+Crypto+Tls+DefaultTlsSrpGroupVerifier")]
    class DefaultTlsSrpGroupVerifier: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsSrpGroupVerifier,
        }
        fields {
            pub mGroups: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            virtual(5) fn Accept(group: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>) -> bool;
            virtual(6) fn AreGroupsEqual(a: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>, b: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>) -> bool;
            virtual(7) fn AreParametersEqual(a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            ctor fn New_0();
            ctor fn New_IList1(groups: __il::Gc<crate::System::Collections::IList>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IList1(groups: __il::Gc<crate::System::Collections::IList>) = ".ctor";
        }
    }
}
