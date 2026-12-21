use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509BasicConstraintsExtension"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509BasicConstraintsExtension", feature = "System+Security+Cryptography+X509Certificates+X509BasicConstraintsExtension")]
    class X509BasicConstraintsExtension: crate::System::Security::Cryptography::X509Certificates::X509Extension, fields_at = 0x21 {
        fields {
            pub _certificateAuthority: bool,
            pub _hasPathLengthConstraint: bool,
            pub _pathLengthConstraint: i32,
            pub _status: crate::System::Security::Cryptography::AsnDecodeStatus,
        }
        consts {
            friendlyName: &'static str = "Basic Constraints";
            oid: &'static str = "2.5.29.19";
        }
        methods {
            virtual(4) fn CopyFrom(asnEncodedData: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>);
            inst fn Decode(extension: __il::Gc<__il::Il2CppArray<u8>>) -> crate::System::Security::Cryptography::AsnDecodeStatus;
            inst fn Encode() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_0();
            ctor fn New_AsnEncodedData__cordl_bool1(encodedBasicConstraints: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>, critical: bool);
            ctor fn New__cordl_bool__cordl_bool_i32__cordl_bool2(certificateAuthority: bool, hasPathLengthConstraint: bool, pathLengthConstraint: i32, critical: bool);
            virtual(6) fn ToString(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_AsnEncodedData__cordl_bool1(encodedBasicConstraints: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>, critical: bool) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool_i32__cordl_bool2(certificateAuthority: bool, hasPathLengthConstraint: bool, pathLengthConstraint: i32, critical: bool) = ".ctor";
            inst fn get_CertificateAuthority() -> bool;
            inst fn get_HasPathLengthConstraint() -> bool;
            inst fn get_PathLengthConstraint() -> i32;
        }
    }
}
