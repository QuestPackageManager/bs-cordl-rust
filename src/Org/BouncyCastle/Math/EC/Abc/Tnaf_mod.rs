use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Abc+Tnaf")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Abc", "Tnaf", feature = "Org+BouncyCastle+Math+EC+Abc+Tnaf")]
    class Tnaf: __il::Il2CppObject {
        consts {
            Pow2Width: i8 = 16i8;
            Width: i8 = 4i8;
        }
        methods {
            static fn ApproximateDivisionByN(k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, vm: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: i8, m: i32, c: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>;
            static fn GetLucas(mu: i8, k: i32, doV: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            static fn GetMu_AbstractF2mCurve0(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mCurve>) -> i8 = "GetMu";
            static fn GetMu_ECFieldElement1(curveA: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> i8 = "GetMu";
            static fn GetMu_i32_2(curveA: i32) -> i8 = "GetMu";
            static fn GetPreComp(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>, a: i8) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>>>;
            static fn GetShiftsForCofactor(h: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> i32;
            static fn GetSi_AbstractF2mCurve0(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mCurve>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>> = "GetSi";
            static fn GetSi_i32_i32_BigInteger1(fieldSize: i32, curveA: i32, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>> = "GetSi";
            static fn GetTw(mu: i8, w: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn MultiplyFromTnaf(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>, u: __il::Gc<__il::Il2CppArray<i8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>;
            static fn MultiplyRTnaf(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>;
            static fn MultiplyTnaf(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>, lambda: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::ZTauElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>;
            ctor fn New();
            static fn Norm_SimpleBigDecimal_SimpleBigDecimal1(mu: i8, u: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>, v: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal> = "Norm";
            static fn Norm_ZTauElement0(mu: i8, lambda: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::ZTauElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger> = "Norm";
            static fn PartModReduction(k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, m: i32, a: i8, s: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, mu: i8, c: i8) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::ZTauElement>;
            static fn Round(lambda0: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>, lambda1: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>, mu: i8) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::ZTauElement>;
            static fn Tau(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>;
            static fn TauAdicNaf(mu: i8, lambda: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::ZTauElement>) -> __il::Gc<__il::Il2CppArray<i8>>;
            static fn TauAdicWNaf(mu: i8, lambda: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::ZTauElement>, width: i8, pow2w: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, tw: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, alpha: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::ZTauElement>>>) -> __il::Gc<__il::Il2CppArray<i8>>;
            inst fn _ctor() = ".ctor";
        }
    }
}
