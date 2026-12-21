use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+ModDetectionCodePacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "ModDetectionCodePacket", feature = "Org+BouncyCastle+Bcpg+ModDetectionCodePacket")]
    class ModDetectionCodePacket: crate::Org::BouncyCastle::Bcpg::ContainedPacket {
        fields {
            pub digest: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            inst fn GetDigest() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_Il2CppArray1(digest: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_Il2CppArray1(digest: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
