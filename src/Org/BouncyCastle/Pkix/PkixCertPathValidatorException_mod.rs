use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixCertPathValidatorException")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixCertPathValidatorException", feature = "Org+BouncyCastle+Pkix+PkixCertPathValidatorException")]
    class PkixCertPathValidatorException: crate::Org::BouncyCastle::Security::GeneralSecurityException {
        fields {
            pub cause: __il::Gc<crate::System::Exception>,
            pub certPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>,
            pub index: i32,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, cause: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Exception_PkixCertPath_i32_3(message: __il::Gc<__il::Il2CppString>, cause: __il::Gc<crate::System::Exception>, certPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>, index: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, cause: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception_PkixCertPath_i32_3(message: __il::Gc<__il::Il2CppString>, cause: __il::Gc<crate::System::Exception>, certPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>, index: i32) = ".ctor";
            inst fn get_CertPath() -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>;
            inst fn get_Index() -> i32;
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
