use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+UserAttributeSubpacketsParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "UserAttributeSubpacketsParser", feature = "Org+BouncyCastle+Bcpg+UserAttributeSubpacketsParser")]
    class UserAttributeSubpacketsParser: __il::Il2CppObject {
        fields {
            pub input: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            ctor fn New(input: __il::Gc<crate::System::IO::Stream>);
            virtual(4) fn ReadPacket() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacket>;
            inst fn _ctor(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
