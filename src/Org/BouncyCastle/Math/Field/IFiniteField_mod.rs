use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Field+IFiniteField")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Field", "IFiniteField", feature = "Org+BouncyCastle+Math+Field+IFiniteField")]
    interface IFiniteField, contract = IFiniteField_Methods {
        methods {
            virtual(0) fn get_Characteristic() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(1) fn get_Dimension() -> i32;
        }
    }
}
