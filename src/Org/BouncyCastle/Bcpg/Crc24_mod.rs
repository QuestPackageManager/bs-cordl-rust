use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Crc24")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "Crc24", feature = "Org+BouncyCastle+Bcpg+Crc24")]
    class Crc24: __il::Il2CppObject {
        fields {
            pub crc: i32,
        }
        consts {
            Crc24Init: i32 = 11994318i32;
            Crc24Poly: i32 = 25578747i32;
        }
        methods {
            inst fn GetValue() -> i32;
            ctor fn New();
            inst fn Reset();
            inst fn Update(b: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_Value() -> i32;
        }
    }
}
