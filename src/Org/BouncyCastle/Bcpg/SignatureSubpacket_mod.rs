use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+SignatureSubpacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "SignatureSubpacket", feature = "Org+BouncyCastle+Bcpg+SignatureSubpacket")]
    class SignatureSubpacket: __il::Il2CppObject {
        fields {
            pub _cordl_type: crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag,
            pub critical: bool,
            pub isLongLength: bool,
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Encode(os: __il::Gc<crate::System::IO::Stream>);
            inst fn GetData() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn IsCritical() -> bool;
            inst fn IsLongLength() -> bool;
            ctor fn New(_cordl_type: crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag, critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(_cordl_type: crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag, critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_SubpacketType() -> crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag;
        }
    }
}
