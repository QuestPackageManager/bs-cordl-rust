use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+LiteralDataPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "LiteralDataPacket", feature = "Org+BouncyCastle+Bcpg+LiteralDataPacket")]
    class LiteralDataPacket: crate::Org::BouncyCastle::Bcpg::InputStreamPacket {
        fields {
            pub format: i32,
            pub fileName: __il::Gc<__il::Il2CppArray<u8>>,
            pub modDate: i64,
        }
        methods {
            inst fn GetRawFileName() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            inst fn _ctor(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn get_FileName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Format() -> i32;
            inst fn get_ModificationTime() -> i64;
        }
    }
}
