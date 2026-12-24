use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+ECPoint")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "ECPoint", feature = "Org+BouncyCastle+Math+EC+ECPoint")]
    class ECPoint: __il::Il2CppObject, contract = ECPoint_Methods {
        fields {
            pub m_curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>,
            pub m_x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>,
            pub m_y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>,
            pub m_zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>,
            pub m_withCompression: bool,
            pub m_preCompTable: __il::Gc<crate::System::Collections::IDictionary>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Math+EC+ECPoint+ValidityCallback")]
            pub ValidityCallback = crate::Org::BouncyCastle::Math::EC::ECPoint_ValidityCallback;
        }
        methods {
            abstract(28) fn Add(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(15) fn CheckNormalized();
            virtual(19) fn CreateScaledPoint(sx: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, sy: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            abstract(7) fn Detach() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(24) fn Equals_ECPoint1(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn GetDetachedPoint() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(25) fn GetEncoded_0() -> __il::Gc<__il::Il2CppArray<u8>> = "GetEncoded";
            abstract(26) fn GetEncoded__cordl_bool1(compressed: bool) -> __il::Gc<__il::Il2CppArray<u8>> = "GetEncoded";
            virtual(2) fn GetHashCode() -> i32;
            static fn GetInitialZCoords(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>;
            virtual(13) fn GetZCoord(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(14) fn GetZCoords() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>;
            inst fn ImplIsValid(decompressed: bool, checkOrder: bool) -> bool;
            virtual(16) fn IsNormalized() -> bool;
            inst fn IsValid() -> bool;
            inst fn IsValidPartial() -> bool;
            abstract(33) fn Multiply(b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            abstract(30) fn Negate() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New_Il2CppArray__cordl_bool1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool);
            ctor fn New__cordl_bool0(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool);
            virtual(17) fn Normalize_0() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "Normalize";
            virtual(18) fn Normalize_ECFieldElement1(zInv: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "Normalize";
            abstract(4) fn SatisfiesCurveEquation() -> bool;
            virtual(5) fn SatisfiesOrder() -> bool;
            virtual(20) fn ScaleX(scale: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(21) fn ScaleXNegateY(scale: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(22) fn ScaleY(scale: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(23) fn ScaleYNegateX(scale: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            abstract(29) fn Subtract(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(35) fn ThreeTimes() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(31) fn TimesPow2(e: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            abstract(32) fn Twice() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(34) fn TwicePlus(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            inst fn _ctor_Il2CppArray__cordl_bool1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool) = ".ctor";
            inst fn _ctor__cordl_bool0(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool) = ".ctor";
            virtual(9) fn get_AffineXCoord() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(10) fn get_AffineYCoord() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            abstract(27) fn get_CompressionYTilde() -> bool;
            virtual(6) fn get_Curve() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            virtual(8) fn get_CurveCoordinateSystem() -> i32;
            inst fn get_IsCompressed() -> bool;
            inst fn get_IsInfinity() -> bool;
            inst fn get_RawXCoord() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            inst fn get_RawYCoord() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            inst fn get_RawZCoords() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>;
            virtual(11) fn get_XCoord() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(12) fn get_YCoord() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+ECPoint+ValidityCallback")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "ECPoint/ValidityCallback", feature = "Org+BouncyCastle+Math+EC+ECPoint+ValidityCallback")]
    class ECPoint_ValidityCallback: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::IPreCompCallback,
        }
        fields {
            pub m_outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
            pub m_decompressed: bool,
            pub m_checkOrder: bool,
        }
        methods {
            ctor fn New(outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, decompressed: bool, checkOrder: bool);
            inst fn Precompute(existing: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>;
            inst fn _ctor(outer: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, decompressed: bool, checkOrder: bool) = ".ctor";
        }
    }
}
