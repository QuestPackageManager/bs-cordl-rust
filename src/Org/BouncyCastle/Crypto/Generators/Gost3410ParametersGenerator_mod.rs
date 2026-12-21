use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+Gost3410ParametersGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "Gost3410ParametersGenerator", feature = "Org+BouncyCastle+Crypto+Generators+Gost3410ParametersGenerator")]
    class Gost3410ParametersGenerator: __il::Il2CppObject {
        fields {
            pub _cordl_size: i32,
            pub typeproc: i32,
            pub init_random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            inst fn GenerateParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410Parameters>;
            inst fn Init(_cordl_size: i32, typeProcedure: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn procedure_A(x0: i32, c: i32, pq: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, _cordl_size: i32) -> i32;
            inst fn procedure_Aa(x0: i64, c: i64, pq: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, _cordl_size: i32) -> i64;
            inst fn procedure_B(x0: i32, c: i32, pq: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>);
            inst fn procedure_Bb(x0: i64, c: i64, pq: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>);
            inst fn procedure_C(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
