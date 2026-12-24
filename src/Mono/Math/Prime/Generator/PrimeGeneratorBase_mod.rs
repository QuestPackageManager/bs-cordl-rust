use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Math+Prime+Generator+PrimeGeneratorBase")]
cordl_type! {
    #[il2cpp("Mono.Math.Prime.Generator", "PrimeGeneratorBase", feature = "Mono+Math+Prime+Generator+PrimeGeneratorBase")]
    class PrimeGeneratorBase: __il::Il2CppObject, contract = PrimeGeneratorBase_Methods {
        methods {
            abstract(7) fn GenerateNewPrime(bits: i32) -> __il::Gc<crate::Mono::Math::BigInteger>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Confidence() -> crate::Mono::Math::Prime::ConfidenceFactor;
            virtual(5) fn get_PrimalityTest() -> __il::Gc<crate::Mono::Math::Prime::PrimalityTest>;
            virtual(6) fn get_TrialDivisionBounds() -> i32;
        }
    }
}
