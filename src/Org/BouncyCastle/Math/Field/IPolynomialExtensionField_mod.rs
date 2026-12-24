use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Field+IPolynomialExtensionField")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Field", "IPolynomialExtensionField", feature = "Org+BouncyCastle+Math+Field+IPolynomialExtensionField")]
    interface IPolynomialExtensionField, contract = IPolynomialExtensionField_Methods {
        implements {
            crate::Org::BouncyCastle::Math::Field::IExtensionField,
            crate::Org::BouncyCastle::Math::Field::IFiniteField,
        }
        methods {
            virtual(0) fn get_MinimalPolynomial() -> __il::Gc<crate::Org::BouncyCastle::Math::Field::IPolynomial>;
        }
    }
}
