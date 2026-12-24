use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+ECCurve")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "ECCurve", feature = "Org+BouncyCastle+Math+EC+ECCurve")]
    class ECCurve: __il::Il2CppObject, contract = ECCurve_Methods {
        fields {
            pub m_field: __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>,
            pub m_a: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>,
            pub m_b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>,
            pub m_order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_coord: i32,
            pub m_endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>,
            pub m_multiplier: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>,
        }
        consts {
            COORD_AFFINE: i32 = 0i32;
            COORD_HOMOGENEOUS: i32 = 1i32;
            COORD_JACOBIAN: i32 = 2i32;
            COORD_JACOBIAN_CHUDNOVSKY: i32 = 3i32;
            COORD_JACOBIAN_MODIFIED: i32 = 4i32;
            COORD_LAMBDA_AFFINE: i32 = 5i32;
            COORD_LAMBDA_PROJECTIVE: i32 = 6i32;
            COORD_SKEWED: i32 = 7i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Math+EC+ECCurve+Config")]
            pub Config = crate::Org::BouncyCastle::Math::EC::ECCurve_Config;
            #[cfg(feature = "Org+BouncyCastle+Math+EC+ECCurve+DefaultLookupTable")]
            pub DefaultLookupTable = crate::Org::BouncyCastle::Math::EC::ECCurve_DefaultLookupTable;
        }
        methods {
            virtual(32) fn CheckPoint(point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>);
            virtual(33) fn CheckPoints_Il2CppArray0(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>) = "CheckPoints";
            virtual(34) fn CheckPoints_i32_i32_1(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, off: i32, len: i32) = "CheckPoints";
            abstract(14) fn CloneCurve() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            virtual(9) fn Configure() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve_Config>;
            virtual(31) fn CreateCacheSafeLookupTable(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, off: i32, len: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECLookupTable>;
            virtual(17) fn CreateDefaultMultiplier() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>;
            virtual(12) fn CreatePoint_BigInteger_BigInteger0(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "CreatePoint";
            virtual(13) fn CreatePoint__cordl_bool1(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "CreatePoint";
            abstract(16) fn CreateRawPoint_Il2CppArray__cordl_bool1(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "CreateRawPoint";
            abstract(15) fn CreateRawPoint__cordl_bool0(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "CreateRawPoint";
            virtual(39) fn DecodePoint(encoded: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            abstract(36) fn DecompressPoint(yTilde: i32, X1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(35) fn Equals_ECCurve0(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            abstract(5) fn FromBigInteger(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            static fn GetAllCoordinateSystems() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(37) fn GetEndomorphism() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(38) fn GetMultiplier() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>;
            virtual(19) fn GetPreCompInfo(point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>;
            virtual(21) fn ImportPoint(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            abstract(6) fn IsValidFieldElement(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            ctor fn New(field: __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>);
            virtual(22) fn NormalizeAll_Il2CppArray0(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>) = "NormalizeAll";
            virtual(23) fn NormalizeAll_i32_i32_ECFieldElement1(points: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, off: i32, len: i32, iso: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) = "NormalizeAll";
            virtual(20) fn Precompute(point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, name: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::IPreCompCallback>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>;
            abstract(7) fn RandomFieldElement(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            abstract(8) fn RandomFieldElementMult(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(18) fn SupportsCoordinateSystem(coord: i32) -> bool;
            virtual(10) fn ValidatePoint_BigInteger_BigInteger0(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "ValidatePoint";
            virtual(11) fn ValidatePoint__cordl_bool1(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "ValidatePoint";
            inst fn _ctor(field: __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>) = ".ctor";
            virtual(26) fn get_A() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(27) fn get_B() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(29) fn get_Cofactor() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(30) fn get_CoordinateSystem() -> i32;
            virtual(25) fn get_Field() -> __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>;
            abstract(4) fn get_FieldSize() -> i32;
            abstract(24) fn get_Infinity() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(28) fn get_Order() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+ECCurve+Config")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "ECCurve/Config", feature = "Org+BouncyCastle+Math+EC+ECCurve+Config")]
    class ECCurve_Config: __il::Il2CppObject {
        fields {
            pub outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>,
            pub coord: i32,
            pub endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>,
            pub multiplier: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>,
        }
        methods {
            inst fn Create() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            ctor fn New(outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, coord: i32, endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>, multiplier: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>);
            inst fn SetCoordinateSystem(coord: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve_Config>;
            inst fn SetEndomorphism(endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve_Config>;
            inst fn SetMultiplier(multiplier: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve_Config>;
            inst fn _ctor(outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, coord: i32, endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>, multiplier: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+ECCurve+DefaultLookupTable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "ECCurve/DefaultLookupTable", feature = "Org+BouncyCastle+Math+EC+ECCurve+DefaultLookupTable")]
    class ECCurve_DefaultLookupTable: crate::Org::BouncyCastle::Math::EC::AbstractECLookupTable {
        fields {
            pub m_outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>,
            pub m_table: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_size: i32,
        }
        methods {
            inst fn CreatePoint(x: __il::Gc<__il::Il2CppArray<u8>>, y: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(7) fn Lookup(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(9) fn LookupVar(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New(outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, table: __il::Gc<__il::Il2CppArray<u8>>, _cordl_size: i32);
            inst fn _ctor(outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, table: __il::Gc<__il::Il2CppArray<u8>>, _cordl_size: i32) = ".ctor";
            virtual(8) fn get_Size() -> i32;
        }
    }
}
