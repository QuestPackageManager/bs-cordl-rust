use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Certificate")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Certificate", feature = "System+Security+Cryptography+X509Certificates+X509Certificate")]
    class X509Certificate: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>,
            pub lazyCertHash: __il::Gc<__il::Il2CppArray<u8>>,
            pub lazySerialNumber: __il::Gc<__il::Il2CppArray<u8>>,
            pub lazyIssuer: __il::Gc<__il::Il2CppString>,
            pub lazySubject: __il::Gc<__il::Il2CppString>,
            pub lazyKeyAlgorithm: __il::Gc<__il::Il2CppString>,
            pub lazyKeyAlgorithmParameters: __il::Gc<__il::Il2CppArray<u8>>,
            pub lazyPublicKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub lazyNotBefore: crate::System::DateTime,
            pub lazyNotAfter: crate::System::DateTime,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(8) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(9) fn Equals_X509Certificate1(other: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>) -> bool = "Equals";
            static fn FormatDate(date: crate::System::DateTime) -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn GetCertHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(11) fn GetCertHashString() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(13) fn GetKeyAlgorithm() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn GetKeyAlgorithmParameters() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetNotAfter() -> crate::System::DateTime;
            inst fn GetNotBefore() -> crate::System::DateTime;
            virtual(15) fn GetPublicKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn GetRawCertData() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetRawCertHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetRawSerialNumber() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(16) fn GetSerialNumber() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(17) fn GetSerialNumberString() -> __il::Gc<__il::Il2CppString>;
            inst fn ImportHandle(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>);
            ctor fn New_0();
            ctor fn New_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString3(fileName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString_X509KeyStorageFlags4(fileName: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>, keyStorageFlags: crate::System::Security::Cryptography::X509Certificates::X509KeyStorageFlags);
            ctor fn New_SerializationInfo_StreamingContext6(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_X509Certificate5(cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>);
            ctor fn New_X509CertificateImpl2(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>);
            virtual(7) fn Reset();
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn ThrowIfInvalid();
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(18) fn ToString__cordl_bool1(fVerbose: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ValidateKeyStorageFlags(keyStorageFlags: crate::System::Security::Cryptography::X509Certificates::X509KeyStorageFlags);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString3(fileName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_X509KeyStorageFlags4(fileName: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>, keyStorageFlags: crate::System::Security::Cryptography::X509Certificates::X509KeyStorageFlags) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext6(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_X509Certificate5(cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>) = ".ctor";
            inst fn _ctor_X509CertificateImpl2(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>) = ".ctor";
            inst fn get_Impl() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>;
            inst fn get_IsValid() -> bool;
            inst fn get_Issuer() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Subject() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
