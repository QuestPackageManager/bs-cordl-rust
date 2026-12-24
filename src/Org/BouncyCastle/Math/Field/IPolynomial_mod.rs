use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Field+IPolynomial")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Field", "IPolynomial", feature = "Org+BouncyCastle+Math+Field+IPolynomial")]
    interface IPolynomial, contract = IPolynomial_Methods {
        methods {
            virtual(1) fn GetExponentsPresent() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(0) fn get_Degree() -> i32;
        }
    }
}
