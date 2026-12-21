use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ServerSrpParams")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ServerSrpParams", feature = "Org+BouncyCastle+Crypto+Tls+ServerSrpParams")]
    class ServerSrpParams: __il::Il2CppObject {
        fields {
            pub m_N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_B: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_s: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(8) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New(N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<__il::Il2CppArray<u8>>, B: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            static fn Parse(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ServerSrpParams>;
            inst fn _ctor(N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<__il::Il2CppArray<u8>>, B: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            virtual(4) fn get_B() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(5) fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(6) fn get_N() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(7) fn get_S() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
