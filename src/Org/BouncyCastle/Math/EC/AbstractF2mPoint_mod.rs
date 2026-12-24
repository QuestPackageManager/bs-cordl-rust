use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+AbstractF2mPoint")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "AbstractF2mPoint", feature = "Org+BouncyCastle+Math+EC+AbstractF2mPoint")]
    class AbstractF2mPoint: crate::Org::BouncyCastle::Math::EC::ECPointBase, contract = AbstractF2mPoint_Methods {
        methods {
            ctor fn New_Il2CppArray__cordl_bool1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool);
            ctor fn New__cordl_bool0(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool);
            virtual(4) fn SatisfiesCurveEquation() -> bool;
            virtual(5) fn SatisfiesOrder() -> bool;
            virtual(20) fn ScaleX(scale: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(21) fn ScaleXNegateY(scale: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(22) fn ScaleY(scale: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(23) fn ScaleYNegateX(scale: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(29) fn Subtract(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(36) fn Tau() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>;
            virtual(37) fn TauPow(pow: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>;
            inst fn _ctor_Il2CppArray__cordl_bool1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool) = ".ctor";
            inst fn _ctor__cordl_bool0(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool) = ".ctor";
        }
    }
}
