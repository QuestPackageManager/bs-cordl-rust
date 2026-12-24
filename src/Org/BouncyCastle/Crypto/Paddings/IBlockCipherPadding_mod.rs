use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Paddings+IBlockCipherPadding")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Paddings", "IBlockCipherPadding", feature = "Org+BouncyCastle+Crypto+Paddings+IBlockCipherPadding")]
    interface IBlockCipherPadding, contract = IBlockCipherPadding_Methods {
        methods {
            virtual(2) fn AddPadding(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32) -> i32;
            virtual(0) fn Init(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            virtual(3) fn PadCount(input: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            virtual(1) fn get_PaddingName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
