use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Field+FiniteFields")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Field", "FiniteFields", feature = "Org+BouncyCastle+Math+Field+FiniteFields")]
    class FiniteFields: __il::Il2CppObject, contract = FiniteFields_Methods {
        methods {
            static fn GetBinaryExtensionField(exponents: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::Field::IPolynomialExtensionField>;
            static fn GetPrimeField(characteristic: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
