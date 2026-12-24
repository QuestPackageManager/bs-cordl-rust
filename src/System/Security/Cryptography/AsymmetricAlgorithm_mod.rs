use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+AsymmetricAlgorithm")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "AsymmetricAlgorithm", feature = "System+Security+Cryptography+AsymmetricAlgorithm")]
    class AsymmetricAlgorithm: __il::Il2CppObject, contract = AsymmetricAlgorithm_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub KeySizeValue: i32,
            pub LegalKeySizesValue: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Security::Cryptography::KeySizes>>>,
        }
        methods {
            inst fn Clear();
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(8) fn FromXmlString(xmlString: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            virtual(9) fn ToXmlString(includePrivateParameters: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_KeySize() -> i32;
            virtual(7) fn set_KeySize(value: i32);
        }
    }
}
