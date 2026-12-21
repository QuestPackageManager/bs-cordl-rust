use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Paddings+ISO10126d2Padding")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Paddings", "ISO10126d2Padding", feature = "Org+BouncyCastle+Crypto+Paddings+ISO10126d2Padding")]
    class ISO10126d2Padding: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Paddings::IBlockCipherPadding,
        }
        fields {
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            inst fn AddPadding(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32) -> i32;
            inst fn Init(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New();
            inst fn PadCount(input: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            inst fn _ctor() = ".ctor";
            inst fn get_PaddingName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
