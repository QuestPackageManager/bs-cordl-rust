use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+FpPoint")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "FpPoint", feature = "Org+BouncyCastle+Math+EC+FpPoint")]
    class FpPoint: crate::Org::BouncyCastle::Math::EC::AbstractFpPoint {
        methods {
            virtual(28) fn Add(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(41) fn CalculateJacobianModifiedW(Z: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, ZSquared: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(7) fn Detach() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(40) fn DoubleProductFromSquares(a: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, aSquared: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, bSquared: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(39) fn Eight(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(38) fn Four(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(42) fn GetJacobianModifiedW() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(13) fn GetZCoord(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(30) fn Negate() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New_ECCurve_ECFieldElement_ECFieldElement0(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>);
            ctor fn New_Il2CppArray__cordl_bool2(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool);
            ctor fn New__cordl_bool1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool);
            virtual(37) fn Three(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(35) fn ThreeTimes() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(31) fn TimesPow2(e: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(32) fn Twice() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(43) fn TwiceJacobianModified(calculateW: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::FpPoint>;
            virtual(34) fn TwicePlus(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(36) fn Two(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            inst fn _ctor_ECCurve_ECFieldElement_ECFieldElement0(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) = ".ctor";
            inst fn _ctor_Il2CppArray__cordl_bool2(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool) = ".ctor";
            inst fn _ctor__cordl_bool1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool) = ".ctor";
        }
    }
}
