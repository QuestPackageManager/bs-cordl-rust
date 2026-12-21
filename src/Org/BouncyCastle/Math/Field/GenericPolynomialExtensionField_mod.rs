use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Field+GenericPolynomialExtensionField")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Field", "GenericPolynomialExtensionField", feature = "Org+BouncyCastle+Math+Field+GenericPolynomialExtensionField")]
    class GenericPolynomialExtensionField: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::Field::IExtensionField,
            crate::Org::BouncyCastle::Math::Field::IFiniteField,
            crate::Org::BouncyCastle::Math::Field::IPolynomialExtensionField,
        }
        fields {
            pub subfield: __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>,
            pub minimalPolynomial: __il::Gc<crate::Org::BouncyCastle::Math::Field::IPolynomial>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(subfield: __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>, polynomial: __il::Gc<crate::Org::BouncyCastle::Math::Field::IPolynomial>);
            inst fn _ctor(subfield: __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>, polynomial: __il::Gc<crate::Org::BouncyCastle::Math::Field::IPolynomial>) = ".ctor";
            virtual(9) fn get_Characteristic() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(12) fn get_Degree() -> i32;
            virtual(10) fn get_Dimension() -> i32;
            virtual(13) fn get_MinimalPolynomial() -> __il::Gc<crate::Org::BouncyCastle::Math::Field::IPolynomial>;
            virtual(11) fn get_Subfield() -> __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>;
        }
    }
}
