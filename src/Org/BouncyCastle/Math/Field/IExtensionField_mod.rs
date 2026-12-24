use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Field+IExtensionField")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Field", "IExtensionField", feature = "Org+BouncyCastle+Math+Field+IExtensionField")]
    interface IExtensionField, contract = IExtensionField_Methods {
        implements {
            crate::Org::BouncyCastle::Math::Field::IFiniteField,
        }
        methods {
            virtual(1) fn get_Degree() -> i32;
            virtual(0) fn get_Subfield() -> __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>;
        }
    }
}
