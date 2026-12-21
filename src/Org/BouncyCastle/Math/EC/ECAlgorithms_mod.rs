use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+ECAlgorithms")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "ECAlgorithms", feature = "Org+BouncyCastle+Math+EC+ECAlgorithms")]
    class ECAlgorithms: __il::Il2CppObject {
        methods {
            static fn CleanPoint(c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn ImplCheckResult(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn ImplShamirsTrickFixedPoint(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, l: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn ImplShamirsTrickJsf(P: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, Q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, l: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn ImplShamirsTrickWNaf_ECEndomorphism_ECPoint_BigInteger_BigInteger1(endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>, P: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, l: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "ImplShamirsTrickWNaf";
            static fn ImplShamirsTrickWNaf_ECPoint_BigInteger_ECPoint_BigInteger0(P: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, Q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, l: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "ImplShamirsTrickWNaf";
            static fn ImplShamirsTrickWNaf_Il2CppArray_Il2CppArray_Il2CppArray_Il2CppArray_Il2CppArray_Il2CppArray2(preCompP: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, preCompNegP: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, wnafP: __il::Gc<__il::Il2CppArray<u8>>, preCompQ: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, preCompNegQ: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, wnafQ: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "ImplShamirsTrickWNaf";
            static fn ImplSumOfMultipliesGlv(ps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, ks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, glvEndomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::GlvEndomorphism>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn ImplSumOfMultiplies_ECEndomorphism_Il2CppArray1(endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>, ps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, ks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "ImplSumOfMultiplies";
            static fn ImplSumOfMultiplies_Il2CppArray0(ps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, ks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "ImplSumOfMultiplies";
            static fn ImplSumOfMultiplies_Il2CppArray_Il2CppArray2(negs: __il::Gc<__il::Il2CppArray<bool>>, infos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::WNafPreCompInfo>>>, wnafs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "ImplSumOfMultiplies";
            static fn ImportPoint(c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn IsF2mCurve(c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>) -> bool;
            static fn IsF2mField(field: __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>) -> bool;
            static fn IsFpCurve(c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>) -> bool;
            static fn IsFpField(field: __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>) -> bool;
            static fn MontgomeryTrick_ECFieldElement1(zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, off: i32, len: i32, scale: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) = "MontgomeryTrick";
            static fn MontgomeryTrick_Il2CppArray_i32_i32_0(zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, off: i32, len: i32) = "MontgomeryTrick";
            ctor fn New();
            static fn ReferenceMultiply(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn ShamirsTrick(P: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, Q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, l: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn SumOfMultiplies(ps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>, ks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn SumOfTwoMultiplies(P: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, Q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn ValidatePoint(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            inst fn _ctor() = ".ctor";
        }
    }
}
