use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+CryptographicOperations")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "CryptographicOperations", feature = "System+Security+Cryptography+CryptographicOperations")]
    class CryptographicOperations: __il::Il2CppObject {
        methods {
            static fn ZeroMemory(buffer: crate::System::Span_1<u8>);
        }
    }
}
