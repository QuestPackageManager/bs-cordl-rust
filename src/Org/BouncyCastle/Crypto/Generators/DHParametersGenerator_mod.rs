use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+DHParametersGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "DHParametersGenerator", feature = "Org+BouncyCastle+Crypto+Generators+DHParametersGenerator")]
    class DHParametersGenerator: __il::Il2CppObject {
        fields {
            pub _cordl_size: i32,
            pub certainty: i32,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            virtual(5) fn GenerateParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>;
            virtual(4) fn Init(_cordl_size: i32, certainty: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
