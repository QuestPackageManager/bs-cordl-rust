use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Custom+Sec+SecT571K1Curve")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Custom.Sec", "SecT571K1Curve", feature = "Org+BouncyCastle+Math+EC+Custom+Sec+SecT571K1Curve")]
    class SecT571K1Curve: crate::Org::BouncyCastle::Math::EC::AbstractF2mCurve {
        fields {
            pub m_infinity: __il::Gc<crate::Org::BouncyCastle::Math::EC::Custom::Sec::SecT571K1Point>,
        }
        consts {
            SECT571K1_DEFAULT_COORDS: i32 = 6i32;
            SECT571K1_FE_LONGS: i32 = 9i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Custom+Sec+SecT571K1Curve+SecT571K1LookupTable")]
            pub SecT571K1LookupTable = crate::Org::BouncyCastle::Math::EC::Custom::Sec::SecT571K1Curve_SecT571K1LookupTable;
        }
        methods {
            virtual(14) fn CloneCurve() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            virtual(31) fn CreateCacheSafeLookupTable(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, off: i32, len: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECLookupTable>;
            virtual(17) fn CreateDefaultMultiplier() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>;
            virtual(16) fn CreateRawPoint_Il2CppArray__cordl_bool1(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "CreateRawPoint";
            virtual(15) fn CreateRawPoint__cordl_bool0(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "CreateRawPoint";
            virtual(5) fn FromBigInteger(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            ctor fn New();
            virtual(18) fn SupportsCoordinateSystem(coord: i32) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_FieldSize() -> i32;
            virtual(24) fn get_Infinity() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(41) fn get_IsKoblitz() -> bool;
            virtual(43) fn get_IsTrinomial() -> bool;
            virtual(44) fn get_K1() -> i32;
            virtual(45) fn get_K2() -> i32;
            virtual(46) fn get_K3() -> i32;
            virtual(42) fn get_M() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Math+EC+Custom+Sec+SecT571K1Curve+SecT571K1LookupTable"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Custom.Sec", "SecT571K1Curve/SecT571K1LookupTable", feature = "Org+BouncyCastle+Math+EC+Custom+Sec+SecT571K1Curve+SecT571K1LookupTable")]
    class SecT571K1Curve_SecT571K1LookupTable: crate::Org::BouncyCastle::Math::EC::AbstractECLookupTable {
        fields {
            pub m_outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::Custom::Sec::SecT571K1Curve>,
            pub m_table: __il::Gc<__il::Il2CppArray<u64>>,
            pub m_size: i32,
        }
        methods {
            inst fn CreatePoint(x: __il::Gc<__il::Il2CppArray<u64>>, y: __il::Gc<__il::Il2CppArray<u64>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(7) fn Lookup(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(9) fn LookupVar(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New(outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::Custom::Sec::SecT571K1Curve>, table: __il::Gc<__il::Il2CppArray<u64>>, _cordl_size: i32);
            inst fn _ctor(outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::Custom::Sec::SecT571K1Curve>, table: __il::Gc<__il::Il2CppArray<u64>>, _cordl_size: i32) = ".ctor";
            virtual(8) fn get_Size() -> i32;
        }
    }
}
