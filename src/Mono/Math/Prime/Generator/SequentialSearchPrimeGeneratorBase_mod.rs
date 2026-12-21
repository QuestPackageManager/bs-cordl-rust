use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Math+Prime+Generator+SequentialSearchPrimeGeneratorBase")]
cordl_type! {
    #[il2cpp("Mono.Math.Prime.Generator", "SequentialSearchPrimeGeneratorBase", feature = "Mono+Math+Prime+Generator+SequentialSearchPrimeGeneratorBase")]
    class SequentialSearchPrimeGeneratorBase: crate::Mono::Math::Prime::Generator::PrimeGeneratorBase {
        methods {
            virtual(9) fn GenerateNewPrime_Il2CppObject1(bits: i32, context: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Mono::Math::BigInteger> = "GenerateNewPrime";
            virtual(7) fn GenerateNewPrime_i32_0(bits: i32) -> __il::Gc<crate::Mono::Math::BigInteger> = "GenerateNewPrime";
            virtual(8) fn GenerateSearchBase(bits: i32, context: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Mono::Math::BigInteger>;
            virtual(10) fn IsPrimeAcceptable(bi: __il::Gc<crate::Mono::Math::BigInteger>, context: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
