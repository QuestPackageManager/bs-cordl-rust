use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Field+GF2Polynomial")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Field", "GF2Polynomial", feature = "Org+BouncyCastle+Math+Field+GF2Polynomial")]
    class GF2Polynomial: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::Field::IPolynomial,
        }
        fields {
            pub exponents: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(7) fn GetExponentsPresent() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(exponents: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn _ctor(exponents: __il::Gc<__il::Il2CppArray<i32>>) = ".ctor";
            virtual(6) fn get_Degree() -> i32;
        }
    }
}
