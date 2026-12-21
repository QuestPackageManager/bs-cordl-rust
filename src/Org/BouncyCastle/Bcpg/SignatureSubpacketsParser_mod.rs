use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+SignatureSubpacketsParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "SignatureSubpacketsParser", feature = "Org+BouncyCastle+Bcpg+SignatureSubpacketsParser")]
    class SignatureSubpacketsParser: __il::Il2CppObject {
        fields {
            pub input: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            inst fn CheckData(data: __il::Gc<__il::Il2CppArray<u8>>, expected: i32, bytesRead: i32, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(input: __il::Gc<crate::System::IO::Stream>);
            inst fn ReadPacket() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>;
            inst fn _ctor(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
