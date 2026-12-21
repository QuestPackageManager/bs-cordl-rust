use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ServerNameList")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ServerNameList", feature = "Org+BouncyCastle+Crypto+Tls+ServerNameList")]
    class ServerNameList: __il::Il2CppObject {
        fields {
            pub mServerNameList: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            static fn CheckNameType(nameTypesSeen: __il::Gc<__il::Il2CppArray<u8>>, nameType: u8) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(5) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New(serverNameList: __il::Gc<crate::System::Collections::IList>);
            static fn Parse(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ServerNameList>;
            inst fn _ctor(serverNameList: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            virtual(4) fn get_ServerNames() -> __il::Gc<crate::System::Collections::IList>;
        }
    }
}
