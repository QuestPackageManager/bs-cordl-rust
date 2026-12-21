use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+StaticTree")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "StaticTree", feature = "Org+BouncyCastle+Utilities+Zlib+StaticTree")]
    class StaticTree: __il::Il2CppObject {
        fields {
            pub static_tree: __il::Gc<__il::Il2CppArray<i16>>,
            pub extra_bits: __il::Gc<__il::Il2CppArray<i32>>,
            pub extra_base: i32,
            pub elems: i32,
            pub max_length: i32,
        }
        consts {
            BL_CODES: i32 = 19i32;
            D_CODES: i32 = 30i32;
            LENGTH_CODES: i32 = 29i32;
            LITERALS: i32 = 256i32;
            L_CODES: i32 = 286i32;
            MAX_BITS: i32 = 15i32;
            MAX_BL_BITS: i32 = 7i32;
        }
        methods {
            ctor fn New(static_tree: __il::Gc<__il::Il2CppArray<i16>>, extra_bits: __il::Gc<__il::Il2CppArray<i32>>, extra_base: i32, elems: i32, max_length: i32);
            inst fn _ctor(static_tree: __il::Gc<__il::Il2CppArray<i16>>, extra_bits: __il::Gc<__il::Il2CppArray<i32>>, extra_base: i32, elems: i32, max_length: i32) = ".ctor";
        }
    }
}
