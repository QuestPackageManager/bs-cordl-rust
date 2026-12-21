use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+Tree")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "Tree", feature = "Org+BouncyCastle+Utilities+Zlib+Tree")]
    class Tree: __il::Il2CppObject {
        fields {
            pub dyn_tree: __il::Gc<__il::Il2CppArray<i16>>,
            pub max_code: i32,
            pub stat_desc: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::StaticTree>,
        }
        consts {
            BL_CODES: i32 = 19i32;
            Buf_size: i32 = 16i32;
            DIST_CODE_LEN: i32 = 512i32;
            D_CODES: i32 = 30i32;
            END_BLOCK: i32 = 256i32;
            HEAP_SIZE: i32 = 573i32;
            LENGTH_CODES: i32 = 29i32;
            LITERALS: i32 = 256i32;
            L_CODES: i32 = 286i32;
            MAX_BITS: i32 = 15i32;
            MAX_BL_BITS: i32 = 7i32;
            REPZ_11_138: i32 = 18i32;
            REPZ_3_10: i32 = 17i32;
            REP_3_6: i32 = 16i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn bi_reverse(code: i32, len: i32) -> i32;
            inst fn build_tree(s: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::Deflate>);
            static fn d_code(dist: i32) -> i32;
            inst fn gen_bitlen(s: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::Deflate>);
            static fn gen_codes(tree: __il::Gc<__il::Il2CppArray<i16>>, max_code: i32, bl_count: __il::Gc<__il::Il2CppArray<i16>>);
        }
    }
}
