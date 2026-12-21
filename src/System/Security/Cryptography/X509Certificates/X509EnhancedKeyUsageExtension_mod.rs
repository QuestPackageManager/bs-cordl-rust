use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509EnhancedKeyUsageExtension"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509EnhancedKeyUsageExtension", feature = "System+Security+Cryptography+X509Certificates+X509EnhancedKeyUsageExtension")]
    class X509EnhancedKeyUsageExtension: crate::System::Security::Cryptography::X509Certificates::X509Extension {
        fields {
            pub _enhKeyUsage: __il::Gc<crate::System::Security::Cryptography::OidCollection>,
            pub _status: crate::System::Security::Cryptography::AsnDecodeStatus,
        }
        methods {
            virtual(4) fn CopyFrom(asnEncodedData: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>);
            inst fn Decode(extension: __il::Gc<__il::Il2CppArray<u8>>) -> crate::System::Security::Cryptography::AsnDecodeStatus;
            inst fn Encode() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_0();
            ctor fn New_AsnEncodedData__cordl_bool1(encodedEnhancedKeyUsages: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>, critical: bool);
            ctor fn New_OidCollection__cordl_bool2(enhancedKeyUsages: __il::Gc<crate::System::Security::Cryptography::OidCollection>, critical: bool);
            virtual(6) fn ToString(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_AsnEncodedData__cordl_bool1(encodedEnhancedKeyUsages: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>, critical: bool) = ".ctor";
            inst fn _ctor_OidCollection__cordl_bool2(enhancedKeyUsages: __il::Gc<crate::System::Security::Cryptography::OidCollection>, critical: bool) = ".ctor";
            inst fn get_EnhancedKeyUsages() -> __il::Gc<crate::System::Security::Cryptography::OidCollection>;
        }
    }
}
