use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsSrpUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsSrpUtilities", feature = "Org+BouncyCastle+Crypto+Tls+TlsSrpUtilities")]
    class TlsSrpUtilities: __il::Il2CppObject, contract = TlsSrpUtilities_Methods {
        methods {
            static fn AddSrpExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>, identity: __il::Gc<__il::Il2CppArray<u8>>);
            static fn CreateSrpExtension(identity: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetSrpExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn IsSrpCipherSuite(cipherSuite: i32) -> bool;
            ctor fn New();
            static fn ReadSrpExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ReadSrpParameter(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn WriteSrpParameter(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, output: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor() = ".ctor";
        }
    }
}
