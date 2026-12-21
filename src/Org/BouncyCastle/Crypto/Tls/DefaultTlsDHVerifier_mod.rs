use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DefaultTlsDHVerifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DefaultTlsDHVerifier", feature = "Org+BouncyCastle+Crypto+Tls+DefaultTlsDHVerifier")]
    class DefaultTlsDHVerifier: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier,
        }
        fields {
            pub mGroups: __il::Gc<crate::System::Collections::IList>,
            pub mMinimumPrimeBits: i32,
        }
        methods {
            virtual(5) fn Accept(dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) -> bool;
            static fn AddDefaultGroup(dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>);
            virtual(7) fn AreGroupsEqual(a: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, b: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) -> bool;
            virtual(8) fn AreParametersEqual(a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            virtual(9) fn CheckGroup(dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) -> bool;
            virtual(10) fn CheckMinimumPrimeBits(dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) -> bool;
            ctor fn New_0();
            ctor fn New_IList_i32_2(groups: __il::Gc<crate::System::Collections::IList>, minimumPrimeBits: i32);
            ctor fn New_i32_1(minimumPrimeBits: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IList_i32_2(groups: __il::Gc<crate::System::Collections::IList>, minimumPrimeBits: i32) = ".ctor";
            inst fn _ctor_i32_1(minimumPrimeBits: i32) = ".ctor";
            virtual(6) fn get_MinimumPrimeBits() -> i32;
        }
    }
}
