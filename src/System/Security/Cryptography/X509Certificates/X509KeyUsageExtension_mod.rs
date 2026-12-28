use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509KeyUsageExtension")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509KeyUsageExtension", feature = "System+Security+Cryptography+X509Certificates+X509KeyUsageExtension")]
    class X509KeyUsageExtension: crate::System::Security::Cryptography::X509Certificates::X509Extension, fields_at = 0x24 {
        fields {
            pub _keyUsages: crate::System::Security::Cryptography::X509Certificates::X509KeyUsageFlags,
            pub _status: crate::System::Security::Cryptography::AsnDecodeStatus,
        }
        consts {
            all: i32 = 33023i32;
            friendlyName: &'static str = "Key Usage";
            oid: &'static str = "2.5.29.15";
        }
        methods {
            virtual(4) fn CopyFrom(asnEncodedData: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>);
            inst fn Decode(extension: __il::Gc<__il::Il2CppArray<u8>>) -> crate::System::Security::Cryptography::AsnDecodeStatus;
            inst fn Encode() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetValidFlags(flags: crate::System::Security::Cryptography::X509Certificates::X509KeyUsageFlags) -> crate::System::Security::Cryptography::X509Certificates::X509KeyUsageFlags;
            ctor fn New_0();
            ctor fn New_AsnEncodedData__cordl_bool1(encodedKeyUsage: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>, critical: bool);
            ctor fn New_X509KeyUsageFlags__cordl_bool2(keyUsages: crate::System::Security::Cryptography::X509Certificates::X509KeyUsageFlags, critical: bool);
            virtual(6) fn ToString(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_AsnEncodedData__cordl_bool1(encodedKeyUsage: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>, critical: bool) = ".ctor";
            inst fn _ctor_X509KeyUsageFlags__cordl_bool2(keyUsages: crate::System::Security::Cryptography::X509Certificates::X509KeyUsageFlags, critical: bool) = ".ctor";
            inst fn get_KeyUsages() -> crate::System::Security::Cryptography::X509Certificates::X509KeyUsageFlags;
        }
    }
}
