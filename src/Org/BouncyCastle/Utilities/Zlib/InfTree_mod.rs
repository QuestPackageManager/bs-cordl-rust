use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+InfTree")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "InfTree", feature = "Org+BouncyCastle+Utilities+Zlib+InfTree")]
    class InfTree: __il::Il2CppObject {
        fields {
            pub hn: __il::Gc<__il::Il2CppArray<i32>>,
            pub v: __il::Gc<__il::Il2CppArray<i32>>,
            pub c: __il::Gc<__il::Il2CppArray<i32>>,
            pub r: __il::Gc<__il::Il2CppArray<i32>>,
            pub u: __il::Gc<__il::Il2CppArray<i32>>,
            pub x: __il::Gc<__il::Il2CppArray<i32>>,
        }
        consts {
            BMAX: i32 = 15i32;
            MANY: i32 = 1440i32;
            Z_BUF_ERROR: i32 = -5i32;
            Z_DATA_ERROR: i32 = -3i32;
            Z_ERRNO: i32 = -1i32;
            Z_MEM_ERROR: i32 = -4i32;
            Z_NEED_DICT: i32 = 2i32;
            Z_OK: i32 = 0i32;
            Z_STREAM_END: i32 = 1i32;
            Z_STREAM_ERROR: i32 = -2i32;
            Z_VERSION_ERROR: i32 = -6i32;
            fixed_bd: i32 = 5i32;
            fixed_bl: i32 = 9i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn huft_build(b: __il::Gc<__il::Il2CppArray<i32>>, bindex: i32, n: i32, s: i32, d: __il::Gc<__il::Il2CppArray<i32>>, e: __il::Gc<__il::Il2CppArray<i32>>, t: __il::Gc<__il::Il2CppArray<i32>>, m: __il::Gc<__il::Il2CppArray<i32>>, hp: __il::Gc<__il::Il2CppArray<i32>>, hn: __il::Gc<__il::Il2CppArray<i32>>, v: __il::Gc<__il::Il2CppArray<i32>>) -> i32;
            inst fn inflate_trees_bits(c: __il::Gc<__il::Il2CppArray<i32>>, bb: __il::Gc<__il::Il2CppArray<i32>>, tb: __il::Gc<__il::Il2CppArray<i32>>, hp: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>) -> i32;
            inst fn inflate_trees_dynamic(nl: i32, nd: i32, c: __il::Gc<__il::Il2CppArray<i32>>, bl: __il::Gc<__il::Il2CppArray<i32>>, bd: __il::Gc<__il::Il2CppArray<i32>>, tl: __il::Gc<__il::Il2CppArray<i32>>, td: __il::Gc<__il::Il2CppArray<i32>>, hp: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>) -> i32;
            static fn inflate_trees_fixed(bl: __il::Gc<__il::Il2CppArray<i32>>, bd: __il::Gc<__il::Il2CppArray<i32>>, tl: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>, td: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>, z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>) -> i32;
            inst fn initWorkArea(vsize: i32);
        }
    }
}
