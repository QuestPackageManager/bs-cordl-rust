use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Field+PrimeField")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Field", "PrimeField", feature = "Org+BouncyCastle+Math+Field+PrimeField")]
    class PrimeField: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::Field::IFiniteField,
        }
        fields {
            pub characteristic: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(characteristic: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn _ctor(characteristic: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            virtual(6) fn get_Characteristic() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(7) fn get_Dimension() -> i32;
        }
    }
}
