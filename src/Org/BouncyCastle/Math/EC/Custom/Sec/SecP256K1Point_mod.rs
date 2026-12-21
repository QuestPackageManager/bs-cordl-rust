use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Custom+Sec+SecP256K1Point")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Custom.Sec", "SecP256K1Point", feature = "Org+BouncyCastle+Math+EC+Custom+Sec+SecP256K1Point")]
    class SecP256K1Point: crate::Org::BouncyCastle::Math::EC::AbstractFpPoint {
        methods {
            virtual(28) fn Add(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(7) fn Detach() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(30) fn Negate() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New_ECCurve_ECFieldElement_ECFieldElement0(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>);
            ctor fn New_Il2CppArray__cordl_bool2(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool);
            ctor fn New__cordl_bool1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool);
            virtual(35) fn ThreeTimes() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(32) fn Twice() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(34) fn TwicePlus(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            inst fn _ctor_ECCurve_ECFieldElement_ECFieldElement0(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) = ".ctor";
            inst fn _ctor_Il2CppArray__cordl_bool2(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool) = ".ctor";
            inst fn _ctor__cordl_bool1(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool) = ".ctor";
        }
    }
}
