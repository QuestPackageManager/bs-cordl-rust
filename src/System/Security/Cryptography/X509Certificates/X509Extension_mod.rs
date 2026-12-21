use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Extension")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Extension", feature = "System+Security+Cryptography+X509Certificates+X509Extension")]
    class X509Extension: crate::System::Security::Cryptography::AsnEncodedData {
        fields {
            pub _critical: bool,
        }
        methods {
            virtual(4) fn CopyFrom(asnEncodedData: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>);
            inst fn FormatUnkownData(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New_Il2CppString_Il2CppArray__cordl_bool1(oid: __il::Gc<__il::Il2CppString>, rawData: __il::Gc<__il::Il2CppArray<u8>>, critical: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray__cordl_bool1(oid: __il::Gc<__il::Il2CppString>, rawData: __il::Gc<__il::Il2CppArray<u8>>, critical: bool) = ".ctor";
            inst fn get_Critical() -> bool;
            inst fn set_Critical(value: bool);
        }
    }
}
