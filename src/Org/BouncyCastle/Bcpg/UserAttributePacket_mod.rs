use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+UserAttributePacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "UserAttributePacket", feature = "Org+BouncyCastle+Bcpg+UserAttributePacket")]
    class UserAttributePacket: crate::Org::BouncyCastle::Bcpg::ContainedPacket {
        fields {
            pub subpackets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacket>>>,
        }
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            inst fn GetSubpackets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacket>>>;
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_Il2CppArray1(subpackets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacket>>>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_Il2CppArray1(subpackets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacket>>>) = ".ctor";
        }
    }
}
