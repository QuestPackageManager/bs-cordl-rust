use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+F2mCurve")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "F2mCurve", feature = "Org+BouncyCastle+Math+EC+F2mCurve")]
    class F2mCurve: crate::Org::BouncyCastle::Math::EC::AbstractF2mCurve {
        fields {
            pub m: i32,
            pub k1: i32,
            pub k2: i32,
            pub k3: i32,
            pub m_infinity: __il::Gc<crate::Org::BouncyCastle::Math::EC::F2mPoint>,
        }
        consts {
            F2M_DEFAULT_COORDS: i32 = 6i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Math+EC+F2mCurve+DefaultF2mLookupTable")]
            pub DefaultF2mLookupTable = crate::Org::BouncyCastle::Math::EC::F2mCurve_DefaultF2mLookupTable;
        }
        methods {
            virtual(14) fn CloneCurve() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            virtual(31) fn CreateCacheSafeLookupTable(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, off: i32, len: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECLookupTable>;
            virtual(17) fn CreateDefaultMultiplier() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>;
            virtual(16) fn CreateRawPoint_Il2CppArray__cordl_bool1(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "CreateRawPoint";
            virtual(15) fn CreateRawPoint__cordl_bool0(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "CreateRawPoint";
            virtual(5) fn FromBigInteger(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            inst fn IsTrinomial() -> bool;
            ctor fn New_BigInteger_BigInteger0(m: i32, k: i32, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_BigInteger_BigInteger_BigInteger_BigInteger1(m: i32, k: i32, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_i32_i32_BigInteger_BigInteger2(m: i32, k1: i32, k2: i32, k3: i32, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_i32_i32_BigInteger_BigInteger_BigInteger_BigInteger3(m: i32, k1: i32, k2: i32, k3: i32, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_i32_i32_ECFieldElement_ECFieldElement_BigInteger_BigInteger4(m: i32, k1: i32, k2: i32, k3: i32, a: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(18) fn SupportsCoordinateSystem(coord: i32) -> bool;
            inst fn _ctor_BigInteger_BigInteger0(m: i32, k: i32, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_BigInteger_BigInteger_BigInteger_BigInteger1(m: i32, k: i32, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_i32_i32_BigInteger_BigInteger2(m: i32, k1: i32, k2: i32, k3: i32, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_i32_i32_BigInteger_BigInteger_BigInteger_BigInteger3(m: i32, k1: i32, k2: i32, k3: i32, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_i32_i32_ECFieldElement_ECFieldElement_BigInteger_BigInteger4(m: i32, k1: i32, k2: i32, k3: i32, a: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            virtual(4) fn get_FieldSize() -> i32;
            virtual(24) fn get_Infinity() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            inst fn get_K1() -> i32;
            inst fn get_K2() -> i32;
            inst fn get_K3() -> i32;
            inst fn get_M() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+F2mCurve+DefaultF2mLookupTable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "F2mCurve/DefaultF2mLookupTable", feature = "Org+BouncyCastle+Math+EC+F2mCurve+DefaultF2mLookupTable")]
    class F2mCurve_DefaultF2mLookupTable: crate::Org::BouncyCastle::Math::EC::AbstractECLookupTable {
        fields {
            pub m_outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::F2mCurve>,
            pub m_table: __il::Gc<__il::Il2CppArray<i64>>,
            pub m_size: i32,
        }
        methods {
            inst fn CreatePoint(x: __il::Gc<__il::Il2CppArray<i64>>, y: __il::Gc<__il::Il2CppArray<i64>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(7) fn Lookup(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(9) fn LookupVar(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New(outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::F2mCurve>, table: __il::Gc<__il::Il2CppArray<i64>>, _cordl_size: i32);
            inst fn _ctor(outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::F2mCurve>, table: __il::Gc<__il::Il2CppArray<i64>>, _cordl_size: i32) = ".ctor";
            virtual(8) fn get_Size() -> i32;
        }
    }
}
