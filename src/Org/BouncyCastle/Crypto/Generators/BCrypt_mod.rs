use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+BCrypt")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "BCrypt", feature = "Org+BouncyCastle+Crypto+Generators+BCrypt")]
    class BCrypt: __il::Il2CppObject {
        fields {
            pub S: __il::Gc<__il::Il2CppArray<u32>>,
            pub P: __il::Gc<__il::Il2CppArray<u32>>,
        }
        consts {
            MAGIC_STRING_LENGTH: i32 = 6i32;
            MAX_COST: i32 = 31i32;
            MAX_PASSWORD_BYTES: i32 = 72i32;
            MIN_COST: i32 = 4i32;
            P_SZ: i32 = 18i32;
            ROUNDS: i32 = 16i32;
            SALT_SIZE_BYTES: i32 = 16i32;
            SBOX_SK: i32 = 256i32;
            SBOX_SK2: i32 = 512i32;
            SBOX_SK3: i32 = 768i32;
        }
        methods {
            inst fn CyclicXorKey(key: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn DeriveRawKey(cost: i32, salt: __il::Gc<__il::Il2CppArray<u8>>, psw: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn EncryptMagicString() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn F(x: u32) -> u32;
            static fn Generate(password: __il::Gc<__il::Il2CppArray<u8>>, salt: __il::Gc<__il::Il2CppArray<u8>>, cost: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn InitState();
            ctor fn New();
            static fn PasswordToByteArray(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ProcessTable(xl: u32, xr: u32, table: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn ProcessTableWithSalt(table: __il::Gc<__il::Il2CppArray<u32>>, salt32Bit: __il::Gc<__il::Il2CppArray<u32>>, iv1: u32, iv2: u32);
            inst fn _ctor() = ".ctor";
        }
    }
}
