use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Paddings+TbcPadding")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Paddings", "TbcPadding", feature = "Org+BouncyCastle+Crypto+Paddings+TbcPadding")]
    class TbcPadding: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Paddings::IBlockCipherPadding,
        }
        methods {
            virtual(9) fn AddPadding(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32) -> i32;
            virtual(8) fn Init(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New();
            virtual(10) fn PadCount(input: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            inst fn _ctor() = ".ctor";
            inst fn get_PaddingName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
