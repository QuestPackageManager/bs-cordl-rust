use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+UserIdPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "UserIdPacket", feature = "Org+BouncyCastle+Bcpg+UserIdPacket")]
    class UserIdPacket: crate::Org::BouncyCastle::Bcpg::ContainedPacket {
        fields {
            pub idData: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            inst fn GetId() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_Il2CppString1(id: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_Il2CppString1(id: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
