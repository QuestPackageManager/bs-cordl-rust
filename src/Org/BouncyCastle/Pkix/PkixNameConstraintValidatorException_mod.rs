use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixNameConstraintValidatorException")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixNameConstraintValidatorException", feature = "Org+BouncyCastle+Pkix+PkixNameConstraintValidatorException")]
    class PkixNameConstraintValidatorException: crate::System::Exception {
        methods {
            ctor fn New(msg: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(msg: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
