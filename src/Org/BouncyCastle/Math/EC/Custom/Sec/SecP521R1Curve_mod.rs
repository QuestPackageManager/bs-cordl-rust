use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Custom+Sec+SecP521R1Curve")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Custom.Sec", "SecP521R1Curve", feature = "Org+BouncyCastle+Math+EC+Custom+Sec+SecP521R1Curve")]
    class SecP521R1Curve: crate::Org::BouncyCastle::Math::EC::AbstractFpCurve {
        fields {
            pub m_infinity: __il::Gc<crate::Org::BouncyCastle::Math::EC::Custom::Sec::SecP521R1Point>,
        }
        consts {
            SECP521R1_DEFAULT_COORDS: i32 = 2i32;
            SECP521R1_FE_INTS: i32 = 17i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Custom+Sec+SecP521R1Curve+SecP521R1LookupTable")]
            pub SecP521R1LookupTable = crate::Org::BouncyCastle::Math::EC::Custom::Sec::SecP521R1Curve_SecP521R1LookupTable;
        }
        methods {
            virtual(14) fn CloneCurve() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            virtual(31) fn CreateCacheSafeLookupTable(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, off: i32, len: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECLookupTable>;
            virtual(16) fn CreateRawPoint_Il2CppArray__cordl_bool1(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "CreateRawPoint";
            virtual(15) fn CreateRawPoint__cordl_bool0(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "CreateRawPoint";
            virtual(5) fn FromBigInteger(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            ctor fn New();
            virtual(7) fn RandomFieldElement(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(8) fn RandomFieldElementMult(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(18) fn SupportsCoordinateSystem(coord: i32) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_FieldSize() -> i32;
            virtual(24) fn get_Infinity() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(40) fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Math+EC+Custom+Sec+SecP521R1Curve+SecP521R1LookupTable"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Custom.Sec", "SecP521R1Curve/SecP521R1LookupTable", feature = "Org+BouncyCastle+Math+EC+Custom+Sec+SecP521R1Curve+SecP521R1LookupTable")]
    class SecP521R1Curve_SecP521R1LookupTable: crate::Org::BouncyCastle::Math::EC::AbstractECLookupTable {
        fields {
            pub m_outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::Custom::Sec::SecP521R1Curve>,
            pub m_table: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_size: i32,
        }
        methods {
            inst fn CreatePoint(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(7) fn Lookup(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(9) fn LookupVar(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New(outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::Custom::Sec::SecP521R1Curve>, table: __il::Gc<__il::Il2CppArray<u32>>, _cordl_size: i32);
            inst fn _ctor(outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::Custom::Sec::SecP521R1Curve>, table: __il::Gc<__il::Il2CppArray<u32>>, _cordl_size: i32) = ".ctor";
            virtual(8) fn get_Size() -> i32;
        }
    }
}
