use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+InfCodes")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "InfCodes", feature = "Org+BouncyCastle+Utilities+Zlib+InfCodes")]
    class InfCodes: __il::Il2CppObject {
        fields {
            pub mode: i32,
            pub len: i32,
            pub tree: __il::Gc<__il::Il2CppArray<i32>>,
            pub tree_index: i32,
            pub need: i32,
            pub lit: i32,
            pub get: i32,
            pub dist: i32,
            pub lbits: u8,
            pub dbits: u8,
            pub ltree: __il::Gc<__il::Il2CppArray<i32>>,
            pub ltree_index: i32,
            pub dtree: __il::Gc<__il::Il2CppArray<i32>>,
            pub dtree_index: i32,
        }
        consts {
            BADCODE: i32 = 9i32;
            COPY: i32 = 5i32;
            DIST: i32 = 3i32;
            DISTEXT: i32 = 4i32;
            END: i32 = 8i32;
            LEN: i32 = 1i32;
            LENEXT: i32 = 2i32;
            LIT: i32 = 6i32;
            START: i32 = 0i32;
            WASH: i32 = 7i32;
            Z_BUF_ERROR: i32 = -5i32;
            Z_DATA_ERROR: i32 = -3i32;
            Z_ERRNO: i32 = -1i32;
            Z_MEM_ERROR: i32 = -4i32;
            Z_NEED_DICT: i32 = 2i32;
            Z_OK: i32 = 0i32;
            Z_STREAM_END: i32 = 1i32;
            Z_STREAM_ERROR: i32 = -2i32;
            Z_VERSION_ERROR: i32 = -6i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn free(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>);
            inst fn inflate_fast(bl: i32, bd: i32, tl: __il::Gc<__il::Il2CppArray<i32>>, tl_index: i32, td: __il::Gc<__il::Il2CppArray<i32>>, td_index: i32, s: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::InfBlocks>, z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>) -> i32;
            inst fn init(bl: i32, bd: i32, tl: __il::Gc<__il::Il2CppArray<i32>>, tl_index: i32, td: __il::Gc<__il::Il2CppArray<i32>>, td_index: i32, z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>);
            inst fn proc(s: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::InfBlocks>, z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, r: i32) -> i32;
        }
    }
}
