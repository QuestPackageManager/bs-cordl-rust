use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ServerName")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ServerName", feature = "Org+BouncyCastle+Crypto+Tls+ServerName")]
    class ServerName: __il::Il2CppObject {
        fields {
            pub mNameType: u8,
            pub mName: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(7) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            virtual(6) fn GetHostName() -> __il::Gc<__il::Il2CppString>;
            static fn IsCorrectType(nameType: u8, name: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New(nameType: u8, name: __il::Gc<__il::Il2CppObject>);
            static fn Parse(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ServerName>;
            inst fn _ctor(nameType: u8, name: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(5) fn get_Name() -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn get_NameType() -> u8;
        }
    }
}
